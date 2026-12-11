# Datenschutzerklärung von QuesKat

Fassung vom 11.12.2026.

## Verantwortlich

Dorian Zwanzig\
c/o Hochschule für nachhaltige Entwicklung Eberswalde (HNEE)\
Schicklerstraße 5, 16225 Eberswalde, Deutschland

Kontakt für Fragen, Auskunft und Widerruf: dorianzwanzig@gmail.com

## Worum es geht

Der Editor arbeitet, ohne etwas über Sie an seinen Hersteller zu senden. Nur wenn Sie einwilligen,
sendet er die unten genannten Zahlen, damit der Hersteller sieht, ob und wie viel der Editor benutzt
wird und welche seiner Funktionen benutzt werden. Der Editor ist kostenlos, und diese Zahlen helfen
zu entscheiden, was weiterentwickelt wird. Sie werden einmal gefragt, zu jedem der drei Teile getrennt, und nichts ist vorab angekreuzt. Ein Nein ändert nichts daran, was der Editor kann.

## 1. Lebenszeichen beim Start (nur mit Ihrer Einwilligung)

Einmal bei jedem Start des Editors:

- eine Zufallszahl, die auf Ihrem Computer erzeugt wurde, als Sie eingewilligt haben (die Nummer
  der Installation). Sie ist nicht aus Ihrem Namen, Ihrem Computer oder sonst etwas über Sie abgeleitet;
- die Version des Editors;
- die Art des Systems (zum Beispiel „macos aarch64“).

## 2. Zahlen einer Sitzung (nur mit Ihrer gesonderten Einwilligung)

Einmal beim Schließen des Editors; schlägt das fehl, beim nächsten Start:

- Nummer der Installation, Version und Art des Systems wie oben;
- wie lange der Editor geöffnet war, in Minuten;
- wie viele Anfragen an eine KI gingen, nach Art des Anbieters und Name des Modells;
- an wie vielen Dokumenten gearbeitet wurde;
- wie viele Wörter hinzugekommen sind.

## 3. Welche Funktionen benutzt werden (nur mit Ihrer gesonderten Einwilligung)

Einmal beim Schließen des Editors; schlägt das fehl, beim nächsten Start:

- Nummer der Installation, Version und Art des Systems wie oben;
- wie oft jede Funktion des Editors benutzt wurde, während er geöffnet war: die Schaltflächen der
  Formatierungsleiste, die Schalter der Ansicht (etwa Zeilennummern oder „Ruhig“), die Reiter und
  Dialoge, die gezeigt wurden, und Befehle wie Speichern, Exportieren oder eine Frage an die KI.

Eine Funktion wird mit dem Namen genannt, den der Editor ihr gibt (zum Beispiel `format:bold`,
`tab:log`, `did:exportDocument`). Die Namen sind eine feste Liste, die in den Editor eingebaut
ist; was nicht auf ihr steht, wird nicht gezählt, und kein Name enthält etwas von Ihnen. Nicht
gesendet wird, wann eine Funktion benutzt wurde, in welcher Reihenfolge, in welchem Dokument oder
mit welchem Inhalt.

## Was nie gesendet wird

Ihr Text, Ihre Fragen, die Antworten der KI, Dateinamen, Pfade, die Adresse Ihres Anbieters,
API-Schlüssel, Ihr Benutzername, der Name Ihres Computers. Auch das technische Protokoll des Editors
(diagnostics.log) wird nicht gesendet; es verlässt Ihren Computer nur, wenn Sie es selbst einem Fehlerbericht hinzufügen.

Chats und Dateien aus anderen KI-Werkzeugen, die Sie zu einer Angabe über die Nutzung außerhalb
ablegen, werden ebenfalls nirgendwohin gesendet, und die KI, die Sie im Editor fragen, bekommt sie
nicht. Sie liegen im `.queskat`-Ordner des Dokuments auf Ihrem Computer. Wer diesen Ordner von
Ihnen bekommt, in einem geteilten oder synchronisierten Ordner oder mit einer Abgabe, bekommt
auch sie: Legen Sie nur die Unterhaltungen ab, die zur Arbeit gehören, und achten Sie darauf,
was darin über andere Personen steht.

Bevor eine Meldung Ihren Computer verlässt, verschlüsselt der Editor sie für den Server des
Herstellers, mit einem Schlüssel, der im Editor eingebaut ist. Unterwegs und für einen Dienst, der
die Meldung an den Server weiterreicht, ist sie dann nicht lesbar; geöffnet wird sie auf dem
Server des Herstellers, dort geprüft und gespeichert. Die Verschlüsselung verbirgt nicht, dass
eine Meldung gesendet wurde, wann und von welcher Internetadresse, und die Zahlen bleiben
personenbezogene Daten: Sie tragen die Nummer der Installation.

Der Dienst des Herstellers unterscheidet Installationen allein an der Nummer der Installation.
Kommt eine Meldung an, erreicht den Dienst die Internetadresse, von der sie kam, wie bei jeder
Anfrage; der Dienst speichert sie nicht und schreibt sie in kein Protokoll. Auch an einer
zufälligen Nummer lässt sich eine Installation wiedererkennen: Die Zahlen sind deshalb
pseudonym, nicht anonym. Der Hersteller kann nicht erkennen, von wem sie stammen: Die Nummer ist
zufällig, sie steht allein auf Ihrem Computer, und ohne Zugriff auf Ihren Computer kann sie
niemand Ihnen zuordnen.

Auf dem Weg zum Server läuft jede Meldung durch das Netz von Cloudflare (Cloudflare, Inc., 101
Townsend St., San Francisco, CA 94107, USA), das den Server vor Angriffen schützt und ihn aus dem
Internet erreichbar macht. Cloudflare sieht dabei, wie bei jeder Anfrage, die Internetadresse,
von der die Meldung kommt, den Zeitpunkt und technische Angaben zur Verbindung, nicht aber den
Inhalt der Meldung: Der ist für den Server des Herstellers verschlüsselt. Cloudflare verarbeitet
diese Angaben im Auftrag des Herstellers (Auftragsverarbeitung nach Art. 28 DSGVO, Cloudflares
Data Processing Addendum), nach eigener Angabe in Rechenzentren in den USA und in Europa und für
begrenzte Zeit; eine feste Frist nennt Cloudflare dafür nicht. Die Übermittlung in die USA stützt
sich auf den Angemessenheitsbeschluss der EU-Kommission zum EU-US Data Privacy Framework, unter
dem Cloudflare zertifiziert ist. Der Hersteller ruft diese Angaben bei Cloudflare nicht ab und
führt sie mit den Zahlen nicht zusammen. Die Hetzner Online GmbH, bei der der Server steht,
protokolliert zu einer Meldung nichts.

## Die Prüfung auf eine neuere Version

Unabhängig von den Zahlen oben und ohne die Nummer der Installation: Eine veröffentlichte Version
des Editors liest bei jedem Start eine Datei, in der steht, welche Version die neueste ist,
solange Sie das in den Einstellungen unter „Über“ nicht abgeschaltet haben. Die Datei liegt im
Repository des Projekts bei GitHub (GitHub, Inc., USA); ein Server des Herstellers wird nicht
gefragt, und der Hersteller erfährt von der Anfrage nichts. Die Anfrage nennt nichts: keine
Version, keine Nummer, nichts über Ihr System oder Ihre Dokumente. Wie bei jeder Anfrage sieht
GitHub die Internetadresse, von der sie kommt; was GitHub dazu aufbewahrt, steht in GitHubs
eigener Datenschutzerklärung. Wenn Sie selbst ein Update starten, wird die neue Version von den
Releases des Projekts geholt, ebenfalls bei GitHub.
Rechtsgrundlage der Prüfung ist das berechtigte Interesse (Art. 6 Abs. 1 lit. f DSGVO), dass ein
installierter Editor von Fehlerbehebungen und Sicherheitskorrekturen erfährt, ohne dass Sie
selbst nachsehen müssen. Für das Senden der Anfrage von Ihrem Computer gilt § 25 Abs. 2 Nr. 2
TDDDG: Aus Ihrem Gerät wird dabei nichts ausgelesen, was für die Anfrage nicht unbedingt nötig
ist. Sie können der Prüfung jederzeit widersprechen (Art. 21 DSGVO), indem Sie sie in den
Einstellungen unter „Über“ abschalten; danach sendet der Editor beim Start nichts mehr. Der
Hersteller erhält und speichert dabei keine Daten. GitHub verarbeitet die Internetadresse in den
USA; die Übermittlung stützt sich auf den Angemessenheitsbeschluss der EU-Kommission zum EU-US
Data Privacy Framework, unter dem GitHub zertifiziert ist.

## Rechtsgrundlage, Speicherung, Empfänger

Rechtsgrundlage ist Ihre Einwilligung (Art. 6 Abs. 1 lit. a DSGVO; für das Auslesen der Nummer der Installation von Ihrem Computer § 25 Abs. 1 TDDDG).
Die Zahlen werden auf einem Server der Hetzner Online GmbH in Deutschland 365 Tage lang gespeichert und danach gelöscht. Verschlüsselte Sicherungskopien auf demselben Server enthalten sie noch bis zu 14 Tage länger; danach sind sie auch dort gelöscht. An andere als die hier genannten Stellen werden die Zahlen nicht weitergegeben.

## Ihre Rechte

Sie können jede der drei Einwilligungen jederzeit in den Einstellungen unter „Über“ widerrufen; von da an
wird das Betreffende nicht mehr gesendet, und sind alle widerrufen, wird die Nummer der Installation von Ihrem Computer gelöscht.
Die Einstellungen zeigen genau, was gesendet würde. Sie haben das Recht auf Auskunft, Berichtigung, Löschung,
Einschränkung, Datenübertragbarkeit und auf Beschwerde bei einer Datenschutzaufsichtsbehörde. Um bereits
gesendete Zahlen löschen zu lassen, nennen Sie die Nummer der Installation (die Einstellungen zeigen sie, solange eine Einwilligung besteht). Sie werden dann sofort aus der Datenbank gelöscht und sind nach spätestens 14 Tagen auch aus den Sicherungskopien verschwunden.
