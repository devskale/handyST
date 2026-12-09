# FORK.md — Wie dieser Fork gepflegt wird

Dieses Repo ist ein **long-lived fork von [cjpais/Handy](https://github.com/cjpais/Handy)**
(Standalone-Repo, kein GitHub-API-Fork). Branch `sttts` trägt die Fork-Entwicklung,
Upstream-Änderungen werden regelmäßig hineingemergt. Diese Datei ist der Fahrplan dafür —
sie ist **fork-eigen** (existiert nicht upstream) und kann daher nie einen Merge-Konflikt produzieren.

## Remotes (Einrichtung)

```bash
git remote add upstream https://github.com/cjpais/Handy.git   # read-only, https genügt
git fetch upstream
```

`origin` = `git@github.com:devskale/handyST.git`. Merges laufen NUR auf dem Mac-Clone;
der DGX-Clone pullt nur.

## Goldene Regeln

1. **Merge, nie rebase.** `sttts` ist gepusht und wird auf mehreren Maschinen geclont —
   History-Rewrite bricht jeden Clone. `git merge upstream/main`, fertig.
2. **Klein und regelmäßig mergen.** Fork-Divergenz verrottet exponentiell — 74 Commits
   Rückstand sind schon Arbeit, 200 sind eine Neuentwicklung. Lieber alle paar Wochen.
3. **Nur Merge-Commits, kein Squash** zwischen `sttts` und `upstream/main` —
   Squash zerstört die Konflikt-Auflösungs-Historie, auf die `rerere` aufbaut.
4. **Nie blind committen:** Merge mit `--no-commit` starten, Hotspots (unten) prüfen,
   Gates laufen lassen, erst dann committen.

## Merge-Workflow

```bash
git checkout sttts
git fetch upstream
git merge --no-commit upstream/main
#   → Konflikte lösen, dabei Hotspot-Checkliste unten durchgehen
bun run check:translations        # MUSS grün sein (siehe Vorfall unten)
grep -m1 '^version' src-tauri/Cargo.toml   # Fork-Nummer? Hotspot „Fork-Version“ unten
bun run build                     # tsc && vite build
git commit                        # Merge-Message: Upstream-Range + Fork-Besonderheiten notieren
git push origin sttts
```

`rerere` ist aktiviert (`git config rerere.enabled true`, repo-lokal): wiederkehrende
Konflikte werden nach dem ersten korrekten Lösen aufgezeichnet und beim nächsten Merge
automatisch wiederverwendet. Gerade bei den i18n-Files zahlt das direkt ein.

## Konflikt-Hotspots — was jeden Merge ÜBERLEBEN muss

Diese Dinge sind in echten Merges schon verloren gegangen (Commits als Beleg):

| Was                            | Wo                                                                            | Beleg-Vorfall                                                                                                                                                                                                                                                                                                          |
| ------------------------------ | ----------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Fork-i18n-Keys**             | `src/i18n/locales/*/translation.json`                                         | `509c8861` — der Upstream-Merge verlor die en-Keys → raw keys in der Settings-UI. Keys: `shortcutBehavior`, `idlePill`, `dictationShortcut`, `favoriteLanguages`, `sidebar.remoteTranscription`, `overlay.dictate`, `overlay.dragTooltip`                                                                              |
| **`silero-vad-v6.2-F32.gguf`** | `src-tauri/resources/models/`                                                 | Merge 2026-11-18 (v0.10.1) — bis dahin verteidigte der Fork das alte `silero_vad_v4.onnx` (vad-rs); seit dem Entscheid unten läuft die VAD über transcribe-cpp und lädt das **gguf**. Ohne es schlägt die VAD-Init fehl                                                                                                |
| **Quit-Verhalten**             | Main-Window-Close-Logik                                                       | `d6d3616d` — Upstream versteckt zu Tray; wir beenden die App (Pill muss mit weg)                                                                                                                                                                                                                                       |
| **Pill-/Overlay-Verhalten**    | Overlay-Anker, Transcript-Retention, Layout                                   | `96159813`, `9a08d45b` — Upstream-Refactors der Overlay-Komponenten regelmäßig gegenprüfen                                                                                                                                                                                                                             |
| **Tray-Helfer**                | `src-tauri/src/tray.rs` (`tray_enabled`, `tray_enabled_for`, `starts_hidden`) | Merge 2026-12-05 (v0.10.2) — die Aufrufe in `lib.rs` und `shortcut/mod.rs` kommen per Auto-Merge mit, der Fork-`tray.rs` ist aber eine eigene, ältere Version. Fehlen die Helfer, bricht der Build. `recreate_tray_icon` und `apply_startup_activation_policy` bleiben draußen (Fork-Entscheid seit dem v0.10.1-Merge) |
| **Fork-Keys in neuen Locales** | `src/i18n/locales/<neu>/translation.json`                                     | Merge 2026-12-05 — HU/HY/TH kamen ohne die 54 Fork-Keys, `check:translations` rot. Auffüllen: fehlende Blätter in der `en`-Key-Reihenfolge aus `en` übernehmen, eigene Übersetzungen unangetastet lassen                                                                                                               |
| **Fork-Version**               | `Cargo.toml`, `tauri.conf.json`, `package.json`, `Cargo.lock`                 | Jeder Upstream-Merge setzt die Fork-Nummer zurück (0.12.5 → 0.10.1 am 2026-11-18, → 0.10.3 am 2026-12-09). Unter dem GitHub-Release 0.12.3 bot der Updater den September-Build an. Fork: **0.13.0**                                                                                                                    |

Faustregel nach jedem Merge: `bun run check:translations` grün **und**
`ls src-tauri/resources/models/silero-vad-v6.2-F32.gguf` existiert **und**
`cargo test` (in `src-tauri/`) grün **und** `bun run loop-test` grün **und** die Fork-Nummer steht in allen vier Versionsdateien (Hotspot „Fork-Version“).
Kommt eine neue Upstream-Sprache dazu (neuer Ordner unter `src/i18n/locales/`),
fehlen dort die Fork-Keys, bis sie aus `en` aufgefüllt sind.
`bun run loop-test` automatisiert den früheren manuellen Smoke-Test (App starten,
Diktat togglen, Pill, Fenster-Close → App-Ende): baut bei Bedarf das Debug-Bundle,
fährt die Checks N-mal in einem isolierten Portable-Datenordner (siehe
`scripts/loop-test.sh`). Der Screen-Check „Pill ist visuell plausibel“ bleibt
semi-manuell — der Pill-Selbsttest prüft die Geometrie, nicht das Aussehen.

## Architektur-Entscheidungen (Upstream-Baum ≠ Fork-Baum)

Diese Punkte sind bewusste Divergenz — bei jedem Merge wieder in Richtung Fork auflösen,
nicht „reparieren“:

1. **Remote-only-Transkription.** Der Fork hat die komplette lokale Engine gelöscht
   (`engine_supervisor/`, `managers/model*`, `commands/models|transcription`, Model-Selector-UI,
   Modell-Katalog). `managers/transcription.rs` bleibt die Fork-Version (Gateway-Streaming via
   `remote_stream`/`remote_transcribe`); Upstream-Refactors daran (Transcription-Trait,
   Chunking-Jobs, `create_detector`-Nutzung) werden verworfen. Die Stream-URL trägt
   `model` und `language` als Query-Parameter (`stream_request_url`): uniinfer
   beendet die Verbindung ohne `?model=` mit 4400, der DGX ignoriert den Parameter.
   Seit 2026-12-09 sind auch `@handy-computer/models` und `scripts/sync-catalog.ts` raus. Die
   Katalog-Dateien (`src-tauri/src/catalog/catalog.json`, `managers/model_capabilities.rs`,
   `src/lib/models/catalog.ts`) kommen bei Upstream-Merges als modify/delete-Konflikt — gelöscht lassen.
2. **VAD über transcribe-cpp/gguf (Entscheid 2026-11-18, Merge auf v0.10.1).** Bis dahin
   nutzte der Fork `vad-rs` + onnx nur für die VAD — ort komplett im Baum nur dafür. Jetzt
   folgt die VAD Upstream (`silero.rs` = upstream, transcribe.cpp-Backend) und ort ist raus.
   Die Fork-VAD-Fixes leben im backend-unabhängigen Smoothing-Layer (`smoothed.rs`: hangover
   pre-roll `ee89c9f0`, `flush_tail`), den Upstream nie anfasst — sie überleben jeden
   Backend-Wechsel. `Cargo.toml`: transcribe-cpp-Tabellen **ohne** vulkan/dynamic-backends
   (VAD ist CPU-only; spart Vulkan-SDK im Build), macOS-arm64 behält metal. Upstreams
   `handy-recorder`-Capture-Stack (CaptureSink/OpenMicrophone) wird NICHT übernommen —
   der Fork-Recorder (rtrb, Mic-Fallback, flush_tail-Aufruf) bleibt.
3. **Notices ohne Overlay.** Das Notices-Framework (upstream) ist übernommen — UI im
   Hauptfenster (`NoticePanel`, Footer-Chip) und Jobs-Events für History-Retry/File-Transkription
   (adaptiert: `transcription_jobs.rs` ruft `tm.transcribe()` statt dem Chunking-Trait, kein
   Model-Unload). Aber: das Fork-Overlay kennt keine Notice-States; `notices.rs::raise` zeigt
   Overlay-Notices bewusst nicht an.
4. **`language_detection` ist ein Typen-Stub.** Nur `LanguageDecision`/`LanguageSource`
   (Speicherformat der History-Einträge) existieren; Detektor/Katalog-Download bleibt
   upstream-only. `system_languages.rs` filtert nicht nach Modell-Katalog (remote: alles
   angeboten), Bokmål kollabiert auf `no`.
5. **Kein Onboarding-Flow, nur Accessibility-Schritt.** Upstreams neues Onboarding
   (#2303, Engine-Vorschau) braucht lokale Modelle — weg. `reset_macos_permission`
   (#1618) hat upstream in v0.10.2 zurückgenommen (b14583ae: `tccutil reset` löschte
   auf macOS 26 frisch erteilte Grants). Das Binding war im Fork nie verdrahtet und
   ist seither ganz weg.
6. **Bindings.ts wird von Hand synchron gehalten** bis zum nächsten `tauri dev`-Lauf
   (Export passiert nur bei Debug-Builds): Notice-/Job-Typen, `spoken_languages`,
   `airpods_mode`, `HistoryEntry.source_name/language*`, `isNoTrayFlagSet` sind
   ergänzt. Nach dem ersten Dev-Lauf prüfen, ob die Regeneration sauber ist.
   Abgleich 2026-12-05 gegen den Debug-Export (126 Commands): nur
   `isUpdateChecksLocked` wich ab — das Hand-Sync hatte Upstreams Umbenennung
   (b0266607) verpasst und rief ein Command, das es nicht gibt. Verwaist und noch
   drin: `LanguageStatus`, `AutoUnavailableReason`, `OrtAcceleratorSetting`,
   `RetiredModel`, `TranscriptionCompleteEvent`, `TranscriptionOutcome`;
   `PillPosition` fehlt. Der Export geht relativ zum Arbeitsverzeichnis nach
   `../src/bindings.ts`: `bun run loop-test` aus `handy/` schreibt ihn damit ins
   Metarepo-Root statt nach `handy/src/`.

## Fork-Inventar (lebendig halten)

Was der Fork gegenüber Upstream trägt — jederzeit regenerieren:

```bash
git log upstream/main..sttts --no-merges --oneline
```

Momentan ~101 eigenständige Commits: Pill-UX, Remote-Transcription (Gateway-Streaming),
VAD-Fixes (hangover pre-roll, tail-flush), i18n-Ausbau, Overlay-Layout.

Klassiker, um veraltete Fork-Änderungen zu entschlacken (upstream hat sie übernommen oder
der Fork hat sie doppelt): `git log upstream/main..sttts --no-merges` durchgehen und prüfen,
ob Commits inzwischen obsolet sind. Der Heavy-Duty-Reset (upstream-Baum + Re-Cherry-Pick,
siehe „Git Tricks for Maintaining a Long-Lived Fork") ist optional und nur bei großer Rot ansetzen.

## Warum kein GitHub-API-Fork?

Ein bestehendes Repo lässt sich nicht in einen Fork umwandeln (nur detach, kein attach).
Der Nutzen (Compare-UI, Sync-Button, PR-Möglichkeit) wiegt den Repo-Wechsel-Churn nicht auf —
es geht kein PR nach upstream. Stand 2026-11 bewusst so entschieden.
