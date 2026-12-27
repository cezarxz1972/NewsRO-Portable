# NewsRO portabil pentru Windows

NewsRO într-un singur folder: îl dezarhivezi și deschizi `NewsRO.exe`. Nu are installer, nu cere drepturi de administrator și nu scrie nimic în afara folderului lui. Repository privat, pornit din [NewsRO-Windows](https://github.com/cezarxz1972/NewsRO-Windows).

## Descarcă

**Releases → NewsRO portabil (draft) → `NewsRO-Portabil.zip`**. E ultima versiune care a trecut toate testele.

1. Dezarhivează folderul unde ai voie să salvezi fișiere (Documente, Desktop, stick USB).
2. Deschide `NewsRO.exe`.

## Ce face diferit

- **Datele stau lângă program**, în `data`: baza de date cu indexul de căutare, cache-urile arhivei, imaginile, setările, jurnalul de erori (`jurnal.txt`) și profilul WebView2. Muți folderul, muți tot; ștergi folderul, nu rămâne nimic din NewsRO.
- **Un folder `NewsRO-Date`** de la versiunile 1.0–1.2 devine `data` la prima pornire, cu tot ce conține. Copiat lângă un `data` în care nu ai salvat încă nimic, îi ia locul. Dacă ai salvat ceva, articolele, site-urile, dosarele, istoricul și marcajele vechi se adaugă la cele noi, iar baza veche rămâne în `data/NewsRO-Date`.
- **O singură copie deodată** pe același folder, chiar dacă e pe un disc comun: a doua spune că folderul e folosit și se închide. O bază de date deteriorată se păstrează cu alt nume, iar știrile salvate, dosarele, site-urile și setările care se mai pot citi trec în una nouă.
- **Fără registry**: NewsRO nu scrie nimic acolo, nici pentru notificări (oprite implicit), care apar printr-o iconiță pusă lângă ceas câteva secunde. Windows ține propriile liste cu programele pornite, iconițele afișate, pentru orice program. Componenta Microsoft WebView2, care desenează fereastra, își notează în registry versiunea și starea, ca în Teams sau Outlook; NewsRO nu poate opri asta.
- **„Salvează ca” și „Alege fișierul”** sunt ferestre ale NewsRO. Cele din Windows scriu în registry folderele și fișierele alese.
- **Sincronizarea** (oprită până alegi un folder) și exporturile scriu doar unde alegi tu. Folderul ales se ține minte cu litera discului, deci pe alt calculator îl alegi din nou dacă are altă literă.
- **Fișierele temporare** ale bazei de date și ale ferestrei stau tot în `data`, în `temp`, golit la fiecare pornire. Pornit direct din arhiva zip, NewsRO cere întâi să o dezarhivezi, pentru că acolo Windows șterge datele.
- **Proxy de companie**: folosește proxy-ul din setările Windows, inclusiv cel detectat automat sau dat printr-un script PAC, și certificatele instalate în Windows. Când laptopul schimbă rețeaua, proxy-ul se caută din nou. Un proxy care cere utilizator și parolă (NTLM, Kerberos) nu este suportat.
- **Certificatele site-urilor** sunt verificate de NewsRO, ca în Chrome, fără listele de revocare pe care Windows le-ar salva în AppData.
- **SmartScreen rămâne pornit** în fereastra aplicației.
- Are nevoie de **WebView2 Runtime**, care vine cu Windows 11 și Microsoft 365. Dacă lipsește, NewsRO spune asta și se închide.

Programul nu este semnat digital. Dacă politica firmei permite doar programe aprobate (AppLocker, WDAC), doar departamentul IT îl poate permite.

**Nu face public acest repository:** conține iconița aleasă de Cezar, care seamănă cu cea Apple News.

## Features

- **Astăzi / Cele mai importante**: stories from all six outlets clustered and ranked (same algorithm as the macOS app), with source pills and coverage lists.
- **Latest** (pinned above "Actualizat HH:mm:ss"): a newest-first wire from the RSS feeds plus each outlet's "latest" page, with seconds where the outlet publishes them, `NOU` badges, an unread badge and source filters. **Ctrl+R / F5** forces a full refresh that skips every cache. "Auto-refresh 60s" is off by default.
- **Search in every year**: what is stored locally shows at once, then each outlet's own archive is read (search pages, author pages, topics, sitemaps of past years). "Oricând", any year or a range (`mai 2022`, `1.03.2021 - 15.03.2021`), also typed among the words (`inundații mai 2012`), **Autori** for everything a journalist signed, **Doar video** with the clip's length, filter chips with counts, Relevanță / Cele mai noi / Cele mai vechi, and "Încarcă articole mai vechi".
- **Cercetare profundă**: reads further into the archives, with live progress, "Oprește", the state of each outlet and "Reîncearcă". It turns itself on for journalists and past years.
- **Date search**: type `5 dec 2023`, `05.12.2023`, `5 decembrie 2023`, `2023-12-05`, `ieri` or `alaltăieri`, optionally followed by keywords. NewsRO reads the outlets' day archives (sitemaps, WordPress API, lists, Agerpres digests) and shows a "📅 Arhiva: <data>" pill with "◀ Ziua anterioară / Ziua următoare ▶".
- **Știrile ProTV back to July 2008**, by day, period, reporter, clip or **microsite** (România, te iubesc!, Inspectorul PRO, I Like IT, iBani, Doctor de Bine, bulletins and every section: see `subsites.rs`). A day is looked up on this computer, in the site's monthly sitemaps (from 2017), in its full list ("Ultimele știri"), then among copies in the Wayback Machine for stories the site lost: the live page first, the copy only when the page is gone. Copies are marked as such.
- **Căutare online** (`Ctrl+Shift+F`): what this computer has, then Google News, and "Caută în toți anii" year by year. Google is asked only when you search. A result opens in the Reader.
- **Arhivă de titluri** and **Arhivă după nume** (Setări, both off until turned on; searches ask the sites themselves): the headlines of all years, and the names in Știrile ProTV's stories, gathered slowly while NewsRO is the window in front (long lists only on mains power). Searches then answer from them at once.
- **Reader View**: clean, ad-free article text with author, reading time, text size and serif controls. Authors are found in the background and saved, so they show everywhere.
- **Video**: nothing is preloaded; lists only show a ▶ Video badge. In the reader, HLS/MP4 plays in a native `<video>` (hls.js is loaded only on demand) through a Rust proxy that sends the right Referer. Observator streams are resolved with the Observator Referer, with an embedded-player fallback and a "Deschide videoclipul în browser" link. Closing the reader tears down every player.
- **Saved articles and history**, stored locally.
- Windows 11 look: Mica backdrop (Windows 11 only), light/dark following the system, Segoe UI Variable.

- **Briefing** (Dimineața 00–13, Seara 13–24, Toată ziua) with "Copiază briefing (Markdown)" and exports (CSV, a page to print or save as PDF, Markdown). Any day, any outlets, any microsites.
- **Ediție pe dată** (right under Briefing): `Știri 15 Februarie 2023` with the Astăzi layout, ranked with that day as the reference time; native date picker, ◀ / ▶ day buttons, the same day in another year, shortcuts Ieri / Acum o săptămână / Acum un an / Acum 10 ani, per-source counts, live progress with **Oprește** and **Reîncearcă**. Outlets differ in how far back they go: Știrile ProTV July 2008, HotNews every day since 2008, Digi24 16 September 2012, Kanal D 2017, Agerpres December 2017, Observator 2020 (its topics and authors, in search, from 2014).
- **ACTUALIZAT** pill when an outlet edits a headline on the same URL (tooltip shows the previous title); **"Se verifică data…"** instead of a guessed "chiar acum"; exact `15 dec. 2026 · 21:37` stamps in search and date editions.
- **Publication vs edit time**: Latest shows when a story was first published and, separately, "Actualizat HH:mm" when the outlet edited it. Digi24's feed only gives the last edit, so its publication times come from the outlet's news sitemap or the article page. A corrected time moves the row to its place; stories without any date wait at the end.
- **Sites that ask for a browser check** (Agerpres on some networks): NewsRO stops asking for 30 minutes (doubling up to 6 h) and starts again when the PC joins another network. "Deschide Agerpres" opens the outlet in a window where the person passes the check; the headlines of that page are then added. Cookies are never copied.
- **Authors**: fetched on demand for visible cards and all search results (4 concurrent, 6 s, cancellable), then swept in the background; clickable to list a journalist's articles.
- **Search**: SQLite FTS5 (diacritic folding incl. ş/ţ, prefix, phrase, substring, multi-word AND) next to the archives (`research.rs` owns a search; `plan.rs` knows each outlet's routes). Requests respect each outlet's robots.txt and are paced per outlet; past sitemaps stay on disk (at most 12 MB, in the app's cache folder); while the window is hidden nothing is asked and no timer runs. The `protv.md` site is never read.
- **Reader**: `Ctrl+F` find bar (Exact toggle, `3 / 17`), `Ctrl+Shift+C` copy menu (citation, Markdown link, clean text, export), "Mod web curat" and "Deschide în browser" for videos, stall recovery.
- **Stocare & Curățare automată** (Setări): live MB breakdown, 40/60/100 MB cap, Zilnic / La 3 zile / Săptămânal / Doar manual, "Curăță cache-ul acum", "Extinde indexul local". Saved articles, custom logos/sources, alert rules and settings are never deleted.
- **Breaking acum / Subiectele zilei** (Astăzi): stories that at least four outlets published within 45 minutes, and the topics most outlets wrote about in the last 24 hours; a topic filters the page. Computed locally after each refresh.
- **Cine a dat primul & ce unghi are** (under an article, or right-click > "Compară relatările"): the outlets in the order they published, with delay, length, quotes and a label (Clickbait / Documentat / Scurt), copied as Markdown. The other texts are read only while the list is on screen, two at a time.
- **Alături** (`Ctrl+\`): two outlets' texts about the same story, side by side; with tabs open, any two articles.
- **Taburi**: `Ctrl`+click, the middle button or "Deschide în tab nou" opens a story beside the one being read, up to 8. Each tab keeps its place and its comparison; only the one in front has a page and a player. `Ctrl+Tab`, `Ctrl+1…8`, `Ctrl+W`, and `Ctrl+T` for a link.
- **Previzualizare** (`Space`): `J` / `K` or the arrows go down a list, `Space` shows the first paragraphs, `Enter` opens, `S` saves.
- **Cod QR pentru telefon** (the Reader's ••• menu): drawn on this computer, nothing is sent anywhere.
- **Citate**, **Evoluția subiectului** (and "Cronologie" in search), **„Dosar: [Nume]"** (quotes, coverage per outlet and every article about a person or institution, exported as Markdown) and the **Fără clickbait** filter: all from the local archive, no AI service.
- **Revista presei**: "Selectează" in search, Ediție pe dată and Articole salvate picks articles and exports them as CSV (opens correctly in Excel), a page to print or save as PDF, or Markdown.
- **ACTUALIZAT > "Vezi ce s-a schimbat"**: the headline, the summary and the text before and after an outlet's edit, paragraph by paragraph and word by word, for articles that were open before the edit.
- **Deschide link…** (`Ctrl+Shift+O`): any article on the web in the Reader, optionally saved offline. Saved articles keep their full text and open without a connection.
- **Arhivă Wayback**: when a page is gone, one click looks for an archived copy on archive.org and opens it in the Reader. Nothing is asked without a click.
- **Copie de rezervă** (Setări): one JSON file with saved articles and their text, own sites, folders, alerts, settings and read marks, in the same format as NewsRO for Mac. An import adds to what is there; it never deletes saved articles.
- **Sincronizare** (Setări): one file (`NewsRO-Sync.json`) in a folder of yours that OneDrive, iCloud Drive or Dropbox already copies keeps saved articles, folders, own sites, alerts and read marks the same on every computer, Mac included. The latest change wins, and a removal travels too. No account, no server.
- **Statistici redacții** and **Stare surse & endpoint-uri** (Setări): who publishes first, categories and top reporters from the local archive; and how each outlet answered last (main route, backup route or none), without extra requests.
- **Own sites** ("Adaugă site…"): any site with an RSS/Atom feed, found from its address with its name and icon; shown in Astăzi, Latest, search and (WordPress) day archives. OPML import and export in Setări.
- **Dosare**: saved filters (words, `"exact phrases"`, `SAU`, author, sources, categories) in the sidebar with an unread count, evaluated in the local index only. "Salvează ca dosar" makes one from a search.
- **Alerte** (Setări, off by default): Windows notifications for watched words and sources, quiet hours, each story once, one summary above 3 at once. With a background check chosen (15/30/60 min) closing the window keeps NewsRO in the notification area; otherwise it exits as before.

Keyboard (`F1` shows all): `Ctrl+K` search, `Ctrl+Shift+F` online search, `Ctrl+F` find in the open article, `F5`/`Ctrl+R` refresh, `Ctrl+S` save, `Ctrl +`/`Ctrl -` text size, `Ctrl+Tab`/`Ctrl+W` next tab and close tab, `Space` quick look, `Esc` or `Alt+←` close the reader.

## Memory and battery design

Measured on Windows Server 2025 with the news open: 121–129 MB private memory, of which NewsRO.exe has 33–42 MB and WebView2 the rest; 39–49 MB minimized, with 0.02–0.12 s of processor time in 30 s. The target of 100 MB with the window open is not met: WebView2 alone takes 82–92 MB.

- **Thumbnails** are downloaded and downsampled in Rust (240, 640 or 960 px edge, JPEG q78) and served through a custom `thumb` protocol, so the WebView never decodes full-size images. A 15 MB in-memory LRU and a 50 MB on-disk LRU hold them.
- Lists use lazy images, `content-visibility` and a capped DOM.
- **Scrolling**: pictures just below the screen are put on disk before their rows arrive; one slow outlet never takes every download, and a host that keeps refusing pictures is left alone for 2 to 30 minutes. Bylines and dates found in the background change the page once it stands still.
- WebView2 starts with background networking, sync, component updates, translation, crash reporting and other services disabled, and at most two renderer processes.
- **Minimized**: timers stop, background author lookups are cancelled, the WebView is hidden, its memory target is set to low and it is suspended (`TrySuspend`). Restoring the window resumes it.
- **Battery**: power state comes from `GetSystemPowerStatus`. Nothing polls while the window is minimized or unfocused (unless background alerts were chosen), or while Battery Saver is on; auto-refresh pauses itself. None of it stops a refresh or an archive search that you started. Requests time out after 8 s, at most 4 enrichment fetches run at once, and only one instance of the app can run.
- **Pace**: a site gets at most eight pages at once, then four a second; Știrile ProTV at most 32 in five minutes; Agerpres and Kanal D the pause their robots.txt asks for. The story you open never waits in that queue. A host that keeps failing is left alone for a while, and a feed that did not change is not downloaded again where the outlet can tell (`304`).

## Architecture

```
crates/newsro-core   pure Rust, no Tauri: networking, parsing, ranking, archives, SQLite, images
src-tauri            the Tauri shell: commands, thumb/media protocols, power, WebView2 tuning
ui                   index.html, styles.css, app.js, views.js, days.js (Briefing, Ediție pe dată, microsites), search.js, online.js, gathered.js (headline archive, name index), personal.js (own sites, folders, alerts, sync), editorial.js (topics, comparison, quotes, timeline, dossiers), tabs.js, quicklook.js, extras.js, outlet logos, icons, hls.js (vendored)
```

- `newsro-core` uses reqwest (rustls with ring, gzip, brotli, HTTP/2), quick-xml, scraper, rusqlite (bundled SQLite), image and chrono-tz (all dates are Europe/Bucharest).
- Everything the UI does goes through typed `#[tauri::command]`s: `get_feed`, `get_latest`, `get_briefing`, `date_archive`, `research_start`, `research_command`, `online_search`, `get_article`, `resolve_video`, the library commands, `power_status` and `app_info`.
- `src-tauri/src/place.rs` decides where files go. The cargo feature `portable` (on by default here) keeps `newsro.sqlite`, `cache/` (pictures, past sitemaps, the headline archive), `web/` and `temp/` in `data` next to the exe. `newsro_core::portable` finds, moves, locks and repairs that folder, `pac.rs` finds the company proxy, `tls.rs` checks certificates and `dialogs.rs` with `ui/files.js` replace the Windows file dialogs.

## Building locally

On Windows 10/11:

1. Install the [Rust toolchain](https://rustup.rs) (stable, MSVC) and the Visual Studio Build Tools with "Desktop development with C++".
2. Install the Tauri CLI: `cargo install tauri-cli --version "^2" --locked`
3. From the repository root:

```powershell
cargo test -p newsro-core          # core tests (also run on Linux/macOS)
cd src-tauri
cargo tauri dev                    # run with hot reload of ui/
cargo tauri build --no-bundle      # target\release\NewsRO.exe
```

No Node.js is needed: the UI is static files in `ui/`.

## Tests

`cargo test` runs the core suite: unit tests for text folding, Romanian date parsing, feed and sitemap parsing, clustering, search, the SQLite store and image caches, plus integration tests on real captures of all six outlets (feeds, homepages and articles in `crates/newsro-core/tests/fixtures`). The CI workflow runs them on Linux before building on Windows, with `node tests/ui/ui.mjs`, which uses the whole interface in Chrome against a stand-in backend.

`cargo run --release -p newsro-core --example archive_days -- protv out.json 2009-03-17 2012-07-29` reads days of an outlet's archive from the live site with the app's own engine and prints what it found.

Then `try-it` uses the finished zip on fresh Windows machines: `person.ps1` runs it from an account without administrator rights, looks for files left outside the folder, moves the folder, takes over a `NewsRO-Date` and starts it from inside the zip; `company.ps1` tries a PAC proxy, a read-only folder and a missing WebView2; `features.ps1` uses every view against the live sites (`smoke.mjs`), also without administrator rights, while Process Monitor records every file and registry change, and `isolation.py` fails the check if NewsRO made one outside its folder. `tests/ui/ui.mjs` runs the interface alone, in a browser, against a stand-in for the Rust side.

## Credits

Outlet names and logos belong to their owners and are shown only to identify the source of each article. hls.js is © its authors, Apache-2.0 (see `ui/vendor/hls.js-LICENSE.txt`).
