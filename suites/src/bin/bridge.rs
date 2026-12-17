//! Development only: serves the editor's commands over HTTP on localhost, so the interface can
//! run in an ordinary browser (`npm run dev` in `ui/`) against the real Rust code and be driven
//! by browser automation. It serves one document, named on the command line, and is never shipped.
//!
//!   cargo run -p queskat-suites --bin bridge -- --document /path/to/file.md \
//!       --backend openai-compatible --base-url http://localhost:11434/v1 --model gemma3:4b
//!
//! The settings live in memory; an API key is read from QUESKAT_API_KEY or set in the dialog
//! for this run only. The Tauri commands in `src-tauri/src/main.rs` are the real thing; this
//! mirrors their names and shapes.

use queskat_app::preferences::Preferences;
use queskat_app::{list_models, make_backend, model_status, tested_models, BackendSettings, ExportOptions, Session};
use queskat_core::host::DiskHost;
use queskat_core::said::Said;
use queskat_core::turn::{Ask, TurnEvent};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

struct Bridge {
    document: Mutex<String>,
    /// Where "Move…" takes the document, in place of a file dialog (`--move-to`).
    move_to: Option<String>,
    session: Mutex<Option<Arc<Session>>>,
    settings: Mutex<BackendSettings>,
    preferences: Mutex<Preferences>,
    key: Mutex<Option<String>>,
    is_first_run: Mutex<bool>,
    /// What opening found about stored files, kept for the run: the page opens the document more than once while it is developed.
    notices: Mutex<Vec<queskat_core::stored::Notice>>,
    /// The newer version the page was told about in this run.
    told: Mutex<Option<String>>,
    /// The version the page skipped in this run.
    skipped: Mutex<Option<String>>,
    terms_agreed: Mutex<bool>,
}

/// Where the bridge asks for a newer version: a server on this computer, named by `QUESKAT_UPDATE_SERVER`, or nowhere.
fn update_server() -> Option<String> {
    queskat_app::update_check::server(std::env::var("QUESKAT_UPDATE_SERVER").ok().as_deref(), env!("CARGO_PKG_VERSION"))
}

impl Bridge {
    fn session(&self) -> Result<Arc<Session>, Said> {
        self.session.lock().unwrap().clone().ok_or_else(|| queskat_core::said!("window.no-document", "No document is open."))
    }

    fn open(&self) -> Result<Value, Said> {
        // with QUESKAT_SETTINGS the projects' settings and the kept layouts are in that folder, as in the app
        let projects = std::env::var("QUESKAT_SETTINGS").ok().filter(|folder| !folder.trim().is_empty()).map(|folder| format!("{folder}/projects"));
        let (session, mut opened) = Session::open_in(Arc::new(DiskHost), &self.document.lock().unwrap().clone(), projects.as_deref())?;
        session.set_kept_states(self.preferences.lock().unwrap().states_to_keep());
        if let Ok(folder) = std::env::var("QUESKAT_SETTINGS") {
            session.set_trust_file(&std::path::Path::new(&folder).join("state.json"));
        }
        let mut open = self.session.lock().unwrap();
        queskat_app::unsaved::hand_over(open.as_deref(), &session, &mut opened);
        *open = Some(Arc::new(session));
        drop(open);
        let mut notices = self.notices.lock().unwrap();
        notices.append(&mut opened.notices);
        opened.notices = notices.clone();
        Ok(json!(opened))
    }

    fn settings_view(&self) -> Value {
        let settings = self.settings.lock().unwrap().clone();
        let key = self.key.lock().unwrap().clone();
        let mut view = json!(settings);
        view["hasKey"] = json!(key.is_some());
        view["isReady"] = json!(make_backend(&settings, key.as_deref()).is_ok());
        view["modelStatus"] = json!(model_status(&tested_models(), &settings.backend, &settings.model));
        view["isFirstRun"] = json!(*self.is_first_run.lock().unwrap());
        view["openAtStart"] = json!(*self.document.lock().unwrap());
        view["preferences"] = json!(*self.preferences.lock().unwrap());
        view["version"] = json!(env!("CARGO_PKG_VERSION"));
        view["system"] = json!(format!("{} {}", std::env::consts::OS, std::env::consts::ARCH));
        view["contact"] = json!(queskat_app::feedback::MAIL);
        view["repository"] = json!(queskat_app::feedback::REPOSITORY);
        view["showTour"] = json!(false);
        // the bridge keeps nothing between starts: a LaTeX document always looks for LaTeX
        view["askAboutLatex"] = json!(true);
        view["notices"] = json!([]);
        // the AI shown is the general one, never a project's own, and the bridge sends no usage figures
        view["general"] = json!(settings);
        view["isAiOwn"] = json!(false);
        view["usage"] = json!({ "isAvailable": false, "isAsked": false, "installation": null });
        view["asking"] = json!(queskat_app::support::Asking::default());
        view["feedbackByMail"] = json!(queskat_app::feedback::has_mail());
        // the bridge asks for agreement to the terms only for a trial (QUESKAT_TERMS_TRIAL=1), and keeps the answer for the run
        let is_due = std::env::var("QUESKAT_TERMS_TRIAL").is_ok_and(|trial| trial == "1") && !*self.terms_agreed.lock().unwrap();
        view["terms"] = json!({ "isDue": is_due, "isChange": false, "version": queskat_app::terms::VERSION });
        view["canCheckForUpdate"] = json!(update_server().is_some());
        view["settingsFolder"] = json!("(the bridge keeps its settings in memory)");
        view
    }

    /// Every command but `ask`, which streams.
    fn command(&self, name: &str, args: &Value, runtime: &tokio::runtime::Runtime) -> Result<Value, Said> {
        let text = |key: &str| args[key].as_str().unwrap_or_default().to_string();
        match name {
            "get_settings" => Ok(self.settings_view()),
            "terms_text" => Ok(json!(queskat_app::terms::text(&text("language")))),
            "privacy_statement" => Ok(json!(queskat_app::usage::statement(&text("language")))),
            "terms_agreed" => {
                *self.terms_agreed.lock().unwrap() = true;
                Ok(Value::Null)
            }
            // the check for a newer version, against a server on this computer (QUESKAT_UPDATE_SERVER); the bridge installs nothing
            "update_at_start" | "check_for_update" => {
                let at_start = name == "update_at_start";
                let Some(server) = update_server().filter(|_| !at_start || self.preferences.lock().unwrap().update_check) else {
                    return if at_start { Ok(Value::Null) } else { Err("This version does not check for updates.".into()) };
                };
                match runtime.block_on(queskat_app::update_check::check(&server, env!("CARGO_PKG_VERSION"))) {
                    Ok(Some(release)) if at_start && self.skipped.lock().unwrap().as_ref() == Some(&release.version) => Ok(Value::Null),
                    Ok(Some(release)) => {
                        let is_news = self.told.lock().unwrap().replace(release.version.clone()).as_ref() != Some(&release.version);
                        Ok(json!({ "state": "newer", "version": release.version, "notes": release.notes, "date": release.date, "isNews": is_news, "canInstall": false }))
                    }
                    Ok(None) => Ok(json!({ "state": "newest" })),
                    Err(_) if at_start => Ok(Value::Null),
                    Err(e) => Err(e),
                }
            }
            "skip_update" => {
                *self.skipped.lock().unwrap() = Some(text("version"));
                Ok(Value::Null)
            }
            "set_settings" => {
                *self.settings.lock().unwrap() = serde_json::from_value(args["settings"].clone()).map_err(|e| e.to_string())?;
                if let Some(key) = args["apiKey"].as_str().filter(|k| !k.trim().is_empty()) {
                    *self.key.lock().unwrap() = Some(key.trim().to_string());
                }
                *self.is_first_run.lock().unwrap() = false;
                Ok(Value::Null)
            }
            "set_preferences" => {
                let saved = serde_json::from_value::<Preferences>(args["preferences"].clone()).map_err(|e| e.to_string())?.within_limits();
                if let Ok(session) = self.session() {
                    apply_here(&session, &saved);
                }
                queskat_app::export::set_latex_dir(&saved.latex_folder);
                *self.preferences.lock().unwrap() = saved.clone();
                Ok(json!(saved))
            }
            // what the open document's project sets for itself, as the app keeps it: without it the settings
            // dialog could save nothing while a document is open, since it saves the project's part first
            "set_project" => {
                let overrides: queskat_core::project::Project = serde_json::from_value(args["overrides"].clone()).map_err(|e| e.to_string())?;
                let session = self.session()?;
                session.set_overrides(overrides)?;
                apply_here(&session, &self.preferences.lock().unwrap());
                Ok(json!(session.project_view()))
            }
            "test_connection" => {
                let settings: BackendSettings = serde_json::from_value(args["settings"].clone()).map_err(|e| e.to_string())?;
                let key = args["apiKey"].as_str().filter(|k| !k.trim().is_empty()).map(String::from).or_else(|| self.key.lock().unwrap().clone());
                let tested = tested_models();
                let models = runtime.block_on(list_models(&settings, key.as_deref()))?;
                Ok(models.into_iter().map(|(id, name)| json!({ "status": model_status(&tested, &settings.backend, &id), "id": id, "name": name })).collect())
            }
            "pick_document" => Ok(json!(*self.document.lock().unwrap())),
            // a path that is given is opened: another file of the project, or a new one
            "open_document" => {
                let path = text("path");
                if !path.is_empty() {
                    *self.document.lock().unwrap() = path;
                }
                self.open()
            }
            "begin_work" => {
                let work: queskat_app::begin::Begin = serde_json::from_value(args["work"].clone()).map_err(|e| e.to_string())?;
                *self.document.lock().unwrap() = queskat_app::begin::begin(&DiskHost, &text("path"), &work)?;
                self.open()
            }
            // no dialog here either: what is begun gets the first free name beside the document
            "pick_new" => {
                let document = self.document.lock().unwrap().clone();
                let free = (1..100)
                    .map(|n| std::path::Path::new(&document).with_file_name(format!("new-{n}")))
                    .find(|file| !file.exists() && !file.with_extension("md").exists() && !file.with_extension("tex").exists());
                Ok(free.map_or(Value::Null, |file| json!(file.to_string_lossy())))
            }
            // no dialogs here: the project is named after the document, a new file gets the first free name beside it
            "pick_project" => Ok(json!(std::path::Path::new(&*self.document.lock().unwrap()).with_extension("queskat.json").to_string_lossy())),
            "pick_new_document" => {
                let document = self.document.lock().unwrap().clone();
                let free = (1..100).map(|n| std::path::Path::new(&document).with_file_name(format!("chapter-{n}.md"))).find(|file| !file.exists());
                Ok(free.map_or(Value::Null, |file| json!(file.to_string_lossy())))
            }
            "project_files" => Ok(self.session()?.project_overview(&text("documentText")).map(|overview| json!(overview))?),
            "make_project" => Ok(self.session()?.make_project(&text("path")).map(|path| json!(path))?),
            "add_project_file" => Ok(self.session()?.add_project_file(&text("path")).map(|_| Value::Null)?),
            "remove_project_file" => Ok(self.session()?.remove_project_file(&text("path")).map(|_| Value::Null)?),
            "order_project_files" => {
                let paths: Vec<String> = serde_json::from_value(args["paths"].clone()).map_err(|e| e.to_string())?;
                self.session()?.order_project_files(&paths).map(|_| Value::Null)
            }
            "rename_project_file" => Ok(self.session()?.rename_project_file(&text("path"), &text("name")).map(|path| json!(path))?),
            "set_project_ai_reads_files" => Ok(self.session()?.set_project_ai_reads_files(args["may"].as_bool().unwrap_or(false)).map(|_| Value::Null)?),
            "set_project_title_page" => {
                let title_page = serde_json::from_value(args["titlePage"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.set_project_title_page(title_page).map(|_| Value::Null)?)
            }
            "set_project_goal" => Ok(self.session()?.set_project_goal(&text("goal"), args["words"].as_u64().map(|words| words as u32)).map(|_| Value::Null)?),
            "save_document" => Ok(self.session()?.save_checked(&text("text")).map(|saved| json!(saved))?),
            "document_on_disk" => Ok(self.session()?.on_disk().map(|found| json!(found))?),
            "reload_document" => Ok(self.session()?.reload(args["unsaved"].as_str()).map(|text| json!(text))?),
            "keep_unsaved" => Ok(self.session()?.keep_unsaved(&text("text")).map(|_| Value::Null)?),
            "drop_unsaved" => {
                self.session()?.drop_unsaved();
                Ok(Value::Null)
            }
            "keep_document" => Ok(self.session()?.keep_mine().map(|_| Value::Null)?),
            "git_state" => Ok(self.session()?.git_state(&text("documentText")).map(|found| json!(found))?),
            "kept_unsaved" => {
                Ok(json!(std::env::var("QUESKAT_SETTINGS").is_ok_and(|folder| queskat_app::unsaved::kept_for(&DiskHost, &text("path"), &format!("{folder}/projects")).is_some())))
            }
            "save_kept_unsaved" => {
                let projects = format!("{}/projects", std::env::var("QUESKAT_SETTINGS").unwrap_or_default());
                Ok(queskat_app::unsaved::save_kept_as(&DiskHost, &text("path"), &projects, &text("target")).map(|_| Value::Null)?)
            }
            "has_key" => Ok(json!(self.key.lock().unwrap().is_some())),
            "git_trust" => {
                let programs: Vec<queskat_app::trust::Program> = serde_json::from_value(args["programs"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.answer_trust(&programs, args["isTrusted"] == json!(true)).map(|_| Value::Null)?)
            }
            "git_set_sidecar" => {
                let choice = serde_json::from_value(args["choice"].clone()).map_err(|e| e.to_string())?;
                Ok(queskat_app::git::set_sidecar(&self.session()?.git_root()?, choice).map(|_| Value::Null)?)
            }
            "git_commit" | "git_untrack_build" => {
                let paths: Vec<String> = serde_json::from_value(args["paths"].clone()).map_err(|e| e.to_string())?;
                let root = self.session()?.git_root()?;
                if name == "git_commit" {
                    return queskat_app::git::commit(&root, &paths, &text("message")).map(|done| json!(done));
                }
                queskat_app::git::untrack_build(&root, &paths, &text("message")).map(|_| Value::Null)
            }
            "git_pull" => Ok(queskat_app::git::pull(&self.session()?.git_root()?).map(|done| json!(done))?),
            "git_push" => Ok(queskat_app::git::push(&self.session()?.git_root()?).map(|done| json!(done))?),
            "git_merge" => Ok(queskat_app::git::merge(&self.session()?.git_root()?).map(|done| json!(done))?),
            "git_conflicts" => Ok(self.session()?.git_conflicts().map(|found| json!(found))?),
            "git_resolve" => {
                let takes: Vec<queskat_app::git::Take> = serde_json::from_value(args["takes"].clone()).map_err(|e| e.to_string())?;
                Ok(queskat_app::git::resolve(&self.session()?.git_root()?, &text("path"), &takes).map(|_| Value::Null)?)
            }
            "git_abort_merge" => Ok(queskat_app::git::abort_merge(&self.session()?.git_root()?).map(|_| Value::Null)?),
            "git_finish_merge" => Ok(queskat_app::git::finish_merge(&self.session()?.git_root()?).map(|_| Value::Null)?),
            "git_stop" => {
                queskat_app::git::stop();
                Ok(Value::Null)
            }
            "report_paste" => Ok(self.session()?.report_paste(&text("pasted"), args["line"].as_u64().unwrap_or(0) as usize, &text("documentText")).map(|found| json!(found))?),
            "state_external" => {
                let stated = serde_json::from_value(args["stated"].clone()).map_err(|e| e.to_string())?;
                self.session()?.state_external(&stated).map(|_| Value::Null)
            }
            "read_chats" => Ok(queskat_app::outside::conversations(&text("path")).map(|found| json!(found))?),
            // no dialog here: an export beside the document, if there is one
            "pick_chat" => {
                let document = self.document.lock().unwrap().clone();
                let beside = ["conversations.json", "chat.jsonl", "chat.pdf"].iter().map(|name| std::path::Path::new(&document).with_file_name(name)).find(|file| file.exists());
                Ok(beside.map_or(Value::Null, |file| json!(file.to_string_lossy())))
            }
            "withdraw_external" => Ok(self.session()?.withdraw_external(&text("id")).map(|_| Value::Null)?),
            "comment_ai_text" => Ok(self.session()?.comment_ai_text(&text("id"), &text("note")).map(|_| Value::Null)?),
            "log_view" => Ok(self.session()?.log_view(&text("documentText")).map(|view| json!(view))?),
            "thread" => Ok(self.session()?.thread(&text("id")).map(|thread| json!(thread))?),
            "saved_states" => Ok(json!(self.session()?.saved_states())),
            "saved_state" => Ok(self.session()?.saved_state(&text("id")).map(|state| json!(state))?),
            "restore_state" => Ok(self.session()?.restore_state(&text("id"), &text("text")).map(|restored| json!(restored))?),
            "hint_marks" => Ok(json!(self.session()?.hint_marks())),
            "set_hint_marks" => {
                let done: Vec<usize> = serde_json::from_value(args["done"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.set_hint_marks(&text("turn"), &done).map(|_| Value::Null)?)
            }
            "annotate" => Ok(self.session()?.annotate(&text("reference"), &text("use"), &text("note")).map(|_| Value::Null)?),
            "set_points" => {
                let points: Vec<String> = serde_json::from_value(args["points"].clone()).unwrap_or_default();
                Ok(self.session()?.set_points(&text("turn"), &points, &text("use"), &text("note")).map(|_| Value::Null)?)
            }
            "party" => Ok(json!(self.session()?.party_view())),
            "project" => Ok(json!(self.session()?.project_view())),
            "link_file" => {
                let personas: Vec<String> = serde_json::from_value(args["personas"].clone()).unwrap_or_default();
                Ok(self.session()?.link_file(&text("path"), &personas).map(|_| json!(self.session().unwrap().project_view()))?)
            }
            "sections" => Ok(json!(queskat_core::part::sections(&text("text"), self.session()?.format()))),
            "figures" => Ok(json!(queskat_core::words::figures(&text("text"), self.session()?.format()))),
            "count_selection" => Ok(json!(queskat_core::words::count_selection(
                &text("text"),
                args["from"].as_u64().unwrap_or(0) as usize,
                args["to"].as_u64().unwrap_or(0) as usize,
                self.session()?.format()
            ))),
            "picture" => Ok(self.session()?.picture(&text("path")).map(|picture| json!(picture))?),
            "picture_shown" => Ok(self.session().map(|session| json!(session.picture_shown(&text("way"))))?),
            "copy_picture" => {
                let session = self.session()?;
                if let Some(into) = args["into"].as_str().filter(|into| *into != session.pictures_folder()) {
                    session.set_pictures_folder(into)?;
                }
                Ok(session.copy_picture(&text("path")).map(|picture| json!(picture))?)
            }
            "paste_picture" => {
                let content: Vec<u8> = serde_json::from_value(args["content"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.paste_picture(&text("kind"), &content).map(|picture| json!(picture))?)
            }
            "pictures_folder" => Ok(json!(self.session()?.pictures_folder())),
            "unlink_file" => Ok(self.session()?.unlink_file(&text("path")).map(|_| json!(self.session().unwrap().project_view()))?),
            "set_prompt" => Ok(self.session()?.set_prompt(&text("id"), &text("prompt")).map(|_| Value::Null)?),
            "set_brief" => Ok(self.session()?.set_brief(&text("key"), &text("body")).map(|_| Value::Null)?),
            "set_member" => Ok(self.session()?.set_member(&text("id"), args["isMember"].as_bool().unwrap_or(false)).map(|_| Value::Null)?),
            "add_expert" => Ok(self.session()?.add_expert(&text("name"), &text("role"), &text("looksAt")).map(|id| json!(id))?),
            "live" => Ok(json!(self.session()?.live_view())),
            "set_live" => {
                let personas: Vec<String> = serde_json::from_value(args["personas"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.set_live(args["isOn"].as_bool().unwrap_or(false), &personas, &text("documentText")).map(|_| Value::Null)?)
            }
            "live_review" | "check_points" => {
                let session = self.session()?;
                let settings = self.settings.lock().unwrap().clone();
                let backend = make_backend(&settings, self.key.lock().unwrap().as_deref())?;
                if name == "live_review" {
                    Ok(runtime.block_on(session.live_review(backend.as_ref(), &settings.model, &text("documentText"))).map(|outcome| json!(outcome))?)
                } else {
                    Ok(runtime.block_on(session.check_points(backend.as_ref(), &settings.model, &text("documentText"))).map(|summary| json!(summary))?)
                }
            }
            "scope" => Ok(json!(self.session()?.scope_view(&text("documentText")))),
            "set_scope_plan" => {
                let plan = serde_json::from_value(args["plan"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.set_scope_plan(&plan, args["isGerman"].as_bool().unwrap_or(false), &text("documentText")).map(|_| Value::Null)?)
            }
            "set_scope" => Ok(self.session()?.set_scope(&text("text"), &text("documentText")).map(|_| Value::Null)?),
            "adopt_log" => {
                self.session()?.adopt(&text("name"), args["folder"].as_str())?;
                self.open()
            }
            // no dialog here: the place named when the bridge was started, if one was
            "pick_move" => Ok(json!(self.move_to)),
            "pictures_to_move" => Ok(json!(self.session()?.pictures_to_move(&text("target"), &text("text")))),
            "move_document" => {
                let session = self.session()?;
                match args["pictures"].as_str() {
                    Some("copy") => session.move_with_pictures(&text("target"), &text("text"), queskat_app::picture::Along::Copy).map(|_| ())?,
                    Some("leave") => session.move_with_pictures(&text("target"), &text("text"), queskat_app::picture::Along::Leave).map(|_| ())?,
                    _ => session.move_document(&text("target"), &text("text"))?,
                }
                *self.document.lock().unwrap() = text("target");
                self.open()
            }
            "sources" => Ok(json!(self.session()?.sources_view(&text("documentText")))),
            // no dialog here: the file beside the document, if there is one
            "pick_bibliography" => {
                let beside = std::path::Path::new(&*self.document.lock().unwrap()).with_file_name("refs.bib");
                Ok(if beside.exists() { json!(beside.to_string_lossy()) } else { Value::Null })
            }
            "add_bibliography" => Ok(self.session()?.add_bibliography(&text("path"), &text("documentText")).map(|_| Value::Null)?),
            "set_style" => Ok(self.session()?.set_style(&text("path"), &text("documentText")).map(|_| Value::Null)?),
            "remove_style" => Ok(self.session()?.remove_style().map(|_| Value::Null)?),
            "remove_bibliography" => Ok(self.session()?.remove_bibliography(&text("path")).map(|_| Value::Null)?),
            "cite_keys" => Ok(json!(runtime.block_on(self.session()?.cite_keys(&text("typed"), &text("documentText"))))),
            "search_sources" => Ok(json!(runtime.block_on(self.session()?.search_sources(&text("query"), &text("documentText"))))),
            "check_references_part" => runtime
                .block_on(self.session()?.check_references_part_online(
                    &text("documentText"),
                    args["from"].as_u64().unwrap_or(0) as usize,
                    args["citedOnly"].as_bool().unwrap_or(false),
                ))
                .map(|found| json!(found)),
            "export_setup" => {
                let session = self.session()?;
                Ok(json!([
                    runtime.block_on(queskat_app::export_tools()),
                    session.export_target(queskat_app::FileFormat::Pdf),
                    session.export_target(queskat_app::FileFormat::Docx),
                    session.export_choice(),
                    session.whole_export()
                ]))
            }
            "layouts" => Ok(json!(self.session()?.layouts())),
            "keep_layout" => {
                let pdf = serde_json::from_value(args["pdf"].clone()).map_err(|e| e.to_string())?;
                let session = self.session()?;
                Ok(session.keep_layout(&text("name"), &pdf).map(|_| json!(session.layouts()))?)
            }
            "remove_layout" => {
                let session = self.session()?;
                Ok(session.remove_layout(&text("name")).map(|_| json!(session.layouts()))?)
            }
            "keep_export_choice" => {
                let pdf = serde_json::from_value(args["pdf"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.keep_export_choice(&pdf).map(|_| Value::Null)?)
            }
            "pick_export" => Ok(args["suggested"].clone()),
            "export_document" => {
                let format = serde_json::from_value(args["format"].clone()).map_err(|e| e.to_string())?;
                let pdf = serde_json::from_value(args["pdf"].clone()).unwrap_or_default();
                Ok(runtime.block_on(self.session()?.export_document_online(format, &text("target"), &text("documentText"), &pdf)).map(|made| json!(made))?)
            }
            "latex_hints" => Ok(json!(self.session()?.latex_hints(&text("documentText"), self.preferences.lock().unwrap().latex_chktex))),
            "latex_view" => Ok(json!(self.session()?.latex_view(&text("documentText")))),
            "latex_here" => Ok(json!(queskat_app::build::latex_here())),
            "latex_in" => Ok(queskat_app::build::latex_in(&text("folder")).map(|here| json!(here))?),
            "latex_asked" => Ok(Value::Null),
            "build_setup" => Ok(self.session()?.build_setup(&text("documentText")).map(|setup| json!(setup))?),
            "build_pdf" => Ok(self.session()?.build_pdf(&text("documentText"), args["engine"].as_str()).map(|built| json!(built))?),
            "stop_build" => {
                self.session()?.stop_build();
                Ok(Value::Null)
            }
            "preview_document" => {
                let format = serde_json::from_value(args["format"].clone()).map_err(|e| e.to_string())?;
                let pdf = serde_json::from_value(args["pdf"].clone()).unwrap_or_default();
                Ok(runtime.block_on(self.session()?.preview_document_online(format, &text("documentText"), &pdf)).map(|made| json!(made))?)
            }
            "export_disclosure" => {
                let options: ExportOptions = serde_json::from_value(args["options"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.export(&options).map(|exported| json!(exported))?)
            }
            "disclosure_existing" => {
                let options: ExportOptions = serde_json::from_value(args["options"].clone()).map_err(|e| e.to_string())?;
                Ok(self.session()?.disclosure_existing(&options).map(|existing| json!(existing))?)
            }
            other => Err(format!("The bridge has no command {other}.").into()),
        }
    }

    /// Writes one JSON line per event, then the result or the error.
    fn ask(&self, args: &Value, runtime: &tokio::runtime::Runtime, stream: &mut TcpStream) {
        let line = |stream: &mut TcpStream, value: Value| {
            let _ = stream.write_all(format!("{value}\n").as_bytes());
            let _ = stream.flush();
        };
        let outcome = (|| {
            let session = self.session()?;
            let settings = self.settings.lock().unwrap().clone();
            let backend = make_backend(&settings, self.key.lock().unwrap().as_deref())?;
            let input = &args["input"];
            let ask = Ask {
                text: input["text"].as_str().unwrap_or_default().to_string(),
                reply_to: input["replyTo"].as_str().map(String::from),
                document_text: input["documentText"].as_str().unwrap_or_default().to_string(),
                model: settings.model,
                persona: input["persona"].as_str().map(String::from),
                command: input["persona"].as_str().map(|_| "ask".to_string()).or_else(|| input["command"].as_str().map(String::from)),
                form: serde_json::from_value(input["form"].clone()).unwrap_or_default(),
                part: serde_json::from_value(input["part"].clone()).ok(),
                reads_project: input["readsProject"].as_bool().unwrap_or(false),
            };
            let mut events = stream.try_clone().map_err(|e| e.to_string())?;
            runtime.block_on(session.ask(backend.as_ref(), ask, &mut |event| {
                let event = match event {
                    TurnEvent::Started { id } => json!({ "kind": "started", "id": id }),
                    TurnEvent::Text(text) => json!({ "kind": "text", "text": text }),
                    TurnEvent::Tool { name } => json!({ "kind": "tool", "name": name }),
                    TurnEvent::Refused { tool, input } => json!({ "kind": "refused", "tool": tool, "input": input }),
                };
                line(&mut events, json!({ "event": event }));
            }))
        })();
        match outcome {
            Ok(o) => line(
                stream,
                json!({ "result": { "id": o.id, "answer": o.answer, "isAiText": o.ai_text_flag, "refused": o.refused, "cutOff": o.cut_off, "withoutTools": o.without_tools } }),
            ),
            Err(error) => line(stream, json!({ "error": error })),
        }
    }
}

fn serve(bridge: &Bridge, mut stream: TcpStream) {
    let (mut request, mut buffer) = (Vec::new(), [0u8; 8192]);
    let (head_end, length) = loop {
        let Ok(n) = stream.read(&mut buffer) else { return };
        request.extend_from_slice(&buffer[..n]);
        let head = String::from_utf8_lossy(&request).to_string();
        if let Some(at) = head.find("\r\n\r\n") {
            let length: usize = head[..at].to_lowercase().split("content-length:").nth(1).and_then(|rest| rest.lines().next()).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            if request.len() >= at + 4 + length {
                break (at + 4, length);
            }
        }
        if n == 0 {
            return;
        }
    };
    let head = String::from_utf8_lossy(&request[..head_end]).to_string();
    let path = head.split_whitespace().nth(1).unwrap_or("");
    let name = path.rsplit('/').next().unwrap_or("");
    let args: Value = serde_json::from_slice(&request[head_end..head_end + length]).unwrap_or(Value::Null);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    if name == "ask" {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/x-ndjson\r\ncache-control: no-cache\r\nconnection: close\r\n\r\n");
        bridge.ask(&args, &runtime, &mut stream);
        return;
    }
    let body = match bridge.command(name, &args, &runtime) {
        Ok(value) => json!({ "ok": value }),
        Err(error) => json!({ "error": error }),
    }
    .to_string();
    let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes());
}

/// The pace of live review, the languages and the form of reports for the open document: the general ones, with
/// what its project sets for itself. The app does the same (`apply_here` in `src-tauri/src/main.rs`).
fn apply_here(session: &Session, general: &Preferences) {
    let here = session.preferences_here(general);
    session.set_pace(here.pace());
    session.set_languages(here.languages());
    session.set_report_form(here.report_form());
    session.set_kept_states(general.states_to_keep());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|at| args.get(at + 1)).cloned();
    let Some(document) = value("--document") else {
        eprintln!("usage: bridge --document FILE.md [--backend B] [--model M] [--base-url URL] [--port 1421] [--first-run]");
        std::process::exit(2);
    };
    let defaults = BackendSettings::default();
    let settings = BackendSettings {
        backend: value("--backend").unwrap_or(defaults.backend),
        model: value("--model").unwrap_or(defaults.model),
        base_url: value("--base-url").unwrap_or_default(),
        max_tokens: 0,
    };
    let bridge = Arc::new(Bridge {
        document: Mutex::new(document),
        move_to: value("--move-to"),
        session: Mutex::default(),
        settings: Mutex::new(settings),
        preferences: Mutex::default(),
        told: Mutex::default(),
        skipped: Mutex::default(),
        terms_agreed: Mutex::default(),
        key: Mutex::new(std::env::var("QUESKAT_API_KEY").ok().filter(|k| !k.trim().is_empty())),
        is_first_run: Mutex::new(args.iter().any(|a| a == "--first-run")),
        notices: Mutex::default(),
    });
    // this computer only
    let listener = TcpListener::bind(("127.0.0.1", value("--port").and_then(|p| p.parse().ok()).unwrap_or(1421))).expect("the bridge's port is taken");
    println!("bridge ready on {}", listener.local_addr().unwrap());
    for stream in listener.incoming().flatten() {
        let bridge = bridge.clone();
        std::thread::spawn(move || serve(&bridge, stream));
    }
}
