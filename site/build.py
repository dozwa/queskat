#!/usr/bin/env python3
"""Builds the landing page into `site/dist`.

    python3 site/build.py                    # the version from `latest.json` on the branch `updates`
    python3 site/build.py --version 0.3.3-alpha --date 2026-12-13
    python3 site/build.py --final            # fails while a placeholder `[[…]]` is open

The texts are in `texts.json` (German and English), the legal pages in `legal/`. The page loads
nothing from other servers; this script needs the standard library only.
"""
import argparse
import json
import pathlib
import re
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ADDRESS = "https://queskat.dorianzwanzig.de"
REPOSITORY = "https://github.com/dozwa/queskat"
MONTHS = {
    "de": "Januar Februar März April Mai Juni Juli August September Oktober November Dezember".split(),
    "en": "January February March April May June July August September October November December".split(),
}
# The pages of each language: its folder (from the root) and the names of the two legal pages.
PAGES = {
    "de": {"dir": "", "imprint_page": "impressum.html", "privacy_page": "datenschutz.html", "name": "Deutsch"},
    "en": {"dir": "en/", "imprint_page": "imprint.html", "privacy_page": "privacy.html", "name": "English"},
}


def released():
    """Version and day of the released app, from `latest.json` on the branch `updates`."""
    text = subprocess.run(
        ["git", "-C", str(HERE), "show", "origin/updates:latest.json"], capture_output=True, text=True, check=True
    ).stdout
    latest = json.loads(text)
    return latest["version"], latest["pub_date"][:10]


def long_date(day, lang):
    year, month, date = (int(part) for part in day.split("-"))
    name = MONTHS[lang][month - 1]
    return f"{date}. {name} {year}" if lang == "de" else f"{date} {name} {year}"


def margin(alt):
    """The page and its margin as an SVG: the author's lines in ink, the AI's notes in blue beside
    them. A rule stands between the two, and nothing blue crosses it."""
    widths = [560, 610, 590, 420, 0, 600, 575, 615, 380, 0, 590, 605, 300]
    lines, notes = [], []
    for row, width in enumerate(widths):
        if width:
            lines.append(f'<rect class="line" x="4" y="{10 + row * 15}" width="{width}" height="5" rx="2.5"/>')
    # a note: a tick at the rule, at the height of the line it is about, and two short strokes of pencil
    for order, (row, first, second) in enumerate([(1, 210, 140), (6, 180, 230), (11, 240, 110)]):
        y = 10 + row * 15
        notes.append(
            f'<g class="note" style="--i:{order}">'
            f'<rect x="672" y="{y + 1.5}" width="22" height="2" rx="1"/>'
            f'<rect x="706" y="{y}" width="{first}" height="5" rx="2.5"/>'
            f'<rect x="706" y="{y + 15}" width="{second}" height="5" rx="2.5"/>'
            "</g>"
        )
    rule = '<rect class="rule" x="660" y="0" width="1.5" height="210"/>'
    return f'<svg viewBox="0 0 964 210" role="img" aria-label="{alt}">' + "".join(lines) + rule + "".join(notes) + "</svg>"


def about(lang, text):
    """What the page is about, for search engines (schema.org)."""
    facts = {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "QuesKat",
        "description": text["description"],
        "url": ADDRESS + "/" + PAGES[lang]["dir"],
        "image": f"{ADDRESS}/img/preview-{lang}.jpg",
        "applicationCategory": "EducationalApplication",
        "operatingSystem": "macOS, Windows, Linux",
        "isAccessibleForFree": True,
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
        "license": "https://opensource.org/license/mit",
        "inLanguage": ["de", "en"],
        "downloadUrl": f"{REPOSITORY}/releases",
        "sameAs": REPOSITORY,
        "author": {"@type": "Person", "name": "Dorian Zwanzig"},
    }
    return json.dumps(facts, ensure_ascii=False)


def sitemap():
    """The two start pages; the legal pages are `noindex` and not in it."""
    links = [("de", "/"), ("en", "/en/"), ("x-default", "/en/")]
    same = "".join(f'    <xhtml:link rel="alternate" hreflang="{lang}" href="{ADDRESS}{path}"/>\n' for lang, path in links)
    pages = "".join(f"  <url>\n    <loc>{ADDRESS}{path}</loc>\n{same}  </url>\n" for path in ("/", "/en/"))
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" '
        f'xmlns:xhtml="http://www.w3.org/1999/xhtml">\n{pages}</urlset>\n'
    )


def fill(template, values):
    """Puts in `{{name}}`, also inside texts put in; an unknown name is an error."""
    for _ in range(3):
        template = re.sub(r"\{\{(\w+)\}\}", lambda found: str(values[found.group(1)]), template)
    return template


def main():
    parser = argparse.ArgumentParser(description="Builds the landing page into site/dist.")
    parser.add_argument("--version")
    parser.add_argument("--date", help="the day of the version, YYYY-MM-DD")
    parser.add_argument("--final", action="store_true", help="fail while a placeholder [[…]] is open")
    args = parser.parse_args()
    version, day = (args.version, args.date) if args.version and args.date else released()

    texts = json.loads((HERE / "texts.json").read_text(encoding="utf-8"))
    page = (HERE / "page.html").read_text(encoding="utf-8")
    legal = (HERE / "legal.html").read_text(encoding="utf-8")
    out = HERE / "dist"
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir()
    for name in ("style.css", "img", "fonts"):
        source = HERE / name
        shutil.copytree(source, out / name) if source.is_dir() else shutil.copy(source, out / name)

    # a release's tag and its files carry the whole version ("0.3.3-alpha"); the page says the number and the stage in words
    files = f"{REPOSITORY}/releases/download/v{version}"
    open_marks = []
    for lang, where in PAGES.items():
        other = "en" if lang == "de" else "de"
        root = "../" if where["dir"] else ""
        values = {
            **texts[lang],
            "lang": lang,
            "root": root,
            "home": "./",
            "address": ADDRESS,
            "path": "/" + where["dir"],
            "other_lang": other,
            "other_name": PAGES[other]["name"],
            "other_home": "en/" if lang == "de" else "../",
            "repository": REPOSITORY,
            "guide": f"{REPOSITORY}/wiki",
            "version": version.split("-")[0],
            "date": long_date(day, lang),
            "url_mac": f"{files}/QuesKat_{version}_aarch64.dmg",
            "url_windows": f"{files}/QuesKat_{version}_x64-setup.exe",
            "url_linux": f"{files}/QuesKat_{version}_amd64.AppImage",
            "url_deb": f"{files}/QuesKat_{version}_amd64.deb",
            "imprint_page": where["imprint_page"],
            "privacy_page": where["privacy_page"],
            "margin": margin(texts[lang]["margin_alt"]),
            "locale": "de_DE" if lang == "de" else "en_GB",
            "about": about(lang, texts[lang]),
        }
        folder = out / where["dir"]
        folder.mkdir(exist_ok=True)
        written = {"index.html": fill(page, values)}
        for source, target, key in (("imprint", "imprint_page", "imprint"), ("privacy", "privacy_page", "privacy")):
            body = (HERE / "legal" / f"{source}.{lang}.html").read_text(encoding="utf-8")
            written[where[target]] = fill(legal, {**values, "legal_title": values[key], "legal_body": body})
        for name, text in written.items():
            (folder / name).write_text(text, encoding="utf-8")
            if "[[" in text:
                open_marks.append(where["dir"] + name)

    (out / "sitemap.xml").write_text(sitemap(), encoding="utf-8")
    # Cloudflare puts its own rules for AI crawlers before these
    (out / "robots.txt").write_text(f"User-agent: *\nAllow: /\n\nSitemap: {ADDRESS}/sitemap.xml\n", encoding="utf-8")

    print(f"Landing page for version {version} ({day}) in {out}")
    if open_marks:
        print("Open placeholders [[…]] in: " + ", ".join(open_marks))
        if args.final:
            sys.exit(1)


if __name__ == "__main__":
    main()
