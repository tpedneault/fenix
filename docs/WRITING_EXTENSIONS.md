# Writing an extension

An extension that runs code is a Rust crate built for WebAssembly
(`wasm32-wasip2`), written with `fenix-extension-api`, plus an
`extension.toml` that says what it is, when it loads, what it may do
and what it adds. Fenix runs it on a thread of its own, in a sandbox.
An extension of data only (themes, snippets, templates, keys, language
files) needs no code: see [Extensions you install](CONFIGURATION.md#extensions-you-install).

## Starting one

`SPC p c` (a new project) has a **Fenix extension · Rust** template: a
command, a page, and the tasks to build, pack and install it. It needs
Rust's WebAssembly target, once:

```text
rustup target add wasm32-wasip2
```

Its tasks (`SPC p t`), or the same from a terminal:

```text
cargo build --release --target wasm32-wasip2
pwsh -File package.ps1             # dist/<id>/ and dist/<id>-<version>.fenixext
pwsh -File package.ps1 -Install    # and installs it into Fenix
```

An extension installed or switched on from the Extensions page is used
at once; one installed with `package.ps1 -Install` (the command line)
within a few seconds, as a running Fenix notices it. Only its themes and
languages wait for the next start, or `SPC q r`. `SPC h l` shows
what each one logs, and why one stopped.

## The extension

```rust
use fenix_extension_api::{export, info, page, Extension, Key, Page};

#[derive(Default)]
struct Counter {
    count: u32,
}

impl Extension for Counter {
    fn run_command(&mut self, id: &str) -> Result<(), String> {
        match id {
            "counter.open" => {
                page::open("main", "Counter");
                Ok(())
            }
            _ => Err(format!("no command {id}")),
        }
    }

    fn page(&mut self, _page: u64, _width: u32, _height: u32) -> Page {
        Page::new().line([page::title("Counter")]).rule().line([page::text(self.count.to_string())]).focus(2).key("j", "count")
    }

    fn page_key(&mut self, page: u64, key: Key) {
        if key == Key::Char('j') {
            self.count += 1;
            info!("counted to {}", self.count);
            page::refresh(page);
        }
    }
}

export!(Counter);
```

It implements only what it needs of `Extension`; the rest have defaults.
One instance lives for as long as Fenix runs it, so its state is its
own fields.

| Method | When Fenix calls it |
|---|---|
| `activate` | Once, when it loads. An error stops it, and says why. |
| `run_command` | One of its commands runs (`[[contributes.commands]]`). |
| `handle` | Something it asked for has come: a timer, a picker's choice, a prompt's text, a process's output or end, an HTTP response, a service's reply; one of its settings changed; or one of its pages came into view or left every pane (`Event::PageShown`), so a hidden page can stop refreshing; a task or a terminal of its own ended (`Event::TaskFinished`, `Event::TerminalClosed`); you moved to another file (`Event::FocusChanged`, its path under `/project`). |
| `page` | Fenix needs one of its pages laid out for its pane: `width` cells wide, `height` lines tall, asked again when either changes. The last page stays on screen while it works on the next. Besides its lines, a canvas page may have backgrounds (`.background(cells, Shade)`: the panel, focus, selection, accent, good, warn, bad, or a colour), underlines, vertical rules (by cell, a wide character two), more focused rows (`.also_focus(cells)`), colours of its own for some cells' text (`.color(cells, (r, g, b))`, over its spans'), and take more keys and the mouse (`.more_keys(true)`, `.mouse(true)`). |
| `page_key` | A key on one of its pages. `q` and `Esc` close the page instead, and Space is the leader, as anywhere -- but while one of the page's key hints names `Esc` (`.key("Esc", "clear")`: a selection to clear), Esc is the page's, as in Visual mode; `q` still closes. `:` stays Fenix's command line. Fenix asks for the page again afterwards. |
| `page_state`, `page_restore` | Saving one of its pages with the session, and opening it again. Fenix asks for the state after each key, keeps it, and restores the page on the next start; a page it can't restore is closed. |
| `serve` | Another extension asks for one of its services (`contributes.services`), or Fenix asks the forge it is (`forge.*`). |
| `surface_input` | A key, the pointer or the wheel on one of its surfaces. |
| `page_closed` | You closed one of its pages or surfaces -- `q`, its buffer -- so what it kept for it can go. Not for one it closed itself. |
| `buffer_changed` | A buffer's text changed, once it's been still for 300 ms: one of its scratch buffers' (`Changed::Scratch(id)`), always; a file's (`Changed::File(path)`, a full path), when it asks (`events = ["changed"]`, with `editor = "read"`). |
| `scratch_closed` | You closed one of its scratch buffers. |
| `focus_moved` | Something else has the focus, when it asks (`events = ["focus"]`), whatever its other permissions: `Focus::File` (its full path with `editor = "read"`, else its path under `/project` when it's there, else none), `Focus::Page` (its kind, and its id when it's one of its own -- `<id>/<kind>` for another extension's, a name for Fenix's: `git`, `settings`, `home`), `Focus::Text` (a buffer that's no file: one of its scratch buffers' id, or none), or `Focus::None` (the explorer). Once as it starts, then as it changes. `Event::FocusChanged` still comes as before. |

| `page_key_press` | On a page that takes more keys: one `page_key` doesn't take -- PageUp, PageDown, Shift with a key that has a name, Ctrl, Alt or the Windows key with others (Ctrl+Z, Ctrl+Shift+Z, Ctrl+A, Ctrl+S) -- with its modifiers, Shift among them. Fenix keeps its own chords (Ctrl+Q, the font's size, Ctrl+O and Ctrl+I, Ctrl+Tab and Ctrl+PageUp/PageDown, Ctrl+\\, Alt+X, and standard keys' Ctrl+K and Ctrl+Shift+P) and the leader. |
| `key_scheme_changed` | API 1.5. You switched between Vim keys and standard keys: a hint that names a key (`key_for`) can be drawn again. |
| `tests_scan`, `tests_plan`, `tests_read`, `tests_step_ended`, `tests_launch` | API 1.6. For one of its test providers: see [Test providers](#test-providers). |
| `page_mouse` | On a page that takes the mouse: a press (its button, and `clicks` 2 for a double click), a drag to another cell, the release, the wheel -- at a cell: its line, its column in characters as `Cells` count them, and the cell (a wide character two). The wheel then doesn't scroll the page. |

These are functions of their own, not `Event`s: what a later 1.x adds
for an extension to hear of is another of them, so an extension built
for 1.0, whose `handle` takes the `Event` it was built with, loads as it
did.

In a canvas a wide character (CJK, an emoji) takes two cells, as
`ui-kit` lays it out: its glyph is spaced to fill them. `Cells` are in
characters still; Fenix counts the cells.

## What it can do

Nothing blocks for long. A call that takes time returns an id at once,
and its answer comes to `handle` as an `Event` with that id.

| | |
|---|---|
| `info!`, `warn!`, `error!` | Log to its output page. |
| `notify(text)` | Say something in Fenix's message line. |
| `Notification::new(summary).body(text).urgency(Urgency::Critical).action(label, command).tag(t).progress(0.4).show()`, `notify_dismiss(tag)` | API 1.3. A notification: a toast in a corner of the window, kept in the history (`SPC o n`), the system's own when Fenix isn't in front -- as the user's settings and rules say. An action is one of its own commands, Fenix's, `url:https://...` or `open:<path>[:line]`; the first is what Enter or a click does. One with the same tag replaces the one showing. Past 10 a minute they're only kept in the history. |
| `page::open`, `page::refresh`, `page::close` | Its pages, built with `Page::new().line([...]).rule().focus(n).key(k, what)`, and runs coloured `title`, `text`, `muted`, `accent`, `good`, `warn`, `bad`. `.popup(line, rows)` draws a menu or a question beside a line; keys still come to the page. |
| `open_text(title, text, language)` | Text read-only in a buffer of its own, highlighted (`json`, `yaml`, `log`). |
| `open_url(url)` | An http(s) URL in the system's browser. |
| `copy(text)` | The clipboard. |
| `status(Some(text))` | Its item in the modeline while it runs; `status(None)` takes it away. |
| `pick(title, items)` | Fenix's picker → `Event::Picked`. |
| `prompt(label, initial)` | A line to type in the modeline → `Event::Prompted`. |
| `host::run_command(id)`, `host::open_file(path, line)` | Run a Fenix command; open a file: under its folders, or a full path Fenix gave it. With `editor = "read"` any other full path opens too, sealed: as text, for you, and `buffer::text` and the rest don't reach it. |
| `setting(key)` | One of its own settings, as text. |
| `host::secret(key)` | A secret its permissions name. |
| `Command::new("git").args([...]).spawn()` | A program → `Event::ProcessOutput`, `Event::ProcessExit`. |
| `.run_in_terminal(title)`, `.run_below(title)` | It in a terminal: in the focused pane, or a new one under it. Its id is for `terminal::stop` (the pane and what it printed stay) and `terminal::restart`, with another command or title → `Event::TerminalClosed` when you close it. |
| `.run_as_task(name)` | It as a task, in Fenix's task output pane, its errors in the quickfix list → `Event::TaskFinished`. One task runs at a time. |
| `HttpRequest::get(url).send()` | HTTP through Fenix's own client → `Event::HttpResponse`. |
| `host::set_timer(ms, repeat)` | `Event::Timer`. |
| `find_program(name, hints)` | Where a program its manifest names is: beside Fenix itself (a program Fenix ships, `fenix-pdfium`), its own tools folder, Fenix's, `PATH`, or one of `hints` (`%LOCALAPPDATA%/Programs/...`, `/tools/x/bin`). A hint `./gradlew` is the project's own, looked at before `PATH`, and on Windows `name.cmd` and `name.bat` are found too (`gradlew.bat`, `mvnw.cmd`). The path it gives may run. |
| `new_project(args)` | The new-project wizard, as `:project-new args` opens it. |
| `project::language_server(languages, Some(&command))` | The language server for those languages (`c`, `cpp`) in its project, in place of Fenix's own; servers running there start again. `None` gives them back; `project::restart_language_server()` restarts them. |
| `project::doctor(&checks)` | Its checks on the project doctor's page: `Check::new(Section::Hardware, "board", Health::Warn, "none chosen").fix("pick a board", "<its command>")`. |
| `project::tasks(&tasks)` | Tasks it offers in the task picker (`SPC t t`), each run with its command's `env` and `cwd`. An env file (`.env`) is its own to read into `env`. |
| `call_service(name, payload)` | Another extension's or Fenix's service → `Event::ServiceReply`. |
| `serve(call, name, payload)` | Its own services: `Some(answer)` now, or `None` and `answer(call, result)` later, once what it asked for has come (an HTTP response). The control channel's methods (`fenix/agenda.tasks`) are answered this way by the extension that serves them. |
| `Page::canvas(grid.finish())` | A page laid out cell by cell, as Fenix lays out its own: `grid::Grid` puts coloured text at a line and column, hairlines, `heading`, a focused row, panels, a popup, pictures and a key strip, and `grid` has `frame`, `fit`, `wrap`, a `/` `Filter` and a field's caret (`edit_line`, `with_caret`). `.typing(true)` while a field has the keyboard (Space, `q`, Esc and pastes, through `page_paste`, are its); `.space(true)` when Space ticks the focused row. |
| `image::load(bytes)`, `image::file(path)` | A picture for its canvases (PNG, JPEG, GIF, WebP): its id and size in pixels, for `Grid::picture`. A file is under its folders, or a full path Fenix gave it. |
| `pick_many(title, items)` | A picker where Tab marks rows → `Event::PickedMany`. |
| `compose(title, verb, initial, allow_empty)` | A pane to write in → `Event::Composed`. |
| `compose_with_ask(title, verb, initial, allow_empty, ask, over_initial)` | API 1.4, with `permissions.agents`. The same pane, and `A` in Normal mode while it's empty has the agent answer `ask` into it, as it writes. With `over_initial`, `initial` is only a starting point (a template), and `A` writes over it until it's been touched. The answer isn't given to the extension: what comes back is what's in the pane when you send it. |
| `here()` | With `editor = "read"`: the file you were in when you ran its command, the selection or the line, its project. The project's `meta` has `("kind", id)` from Fenix 1.6 -- `rust`, a pack's `java`, `other` -- and its Jira key as `("jira", key)` when it has one; look a pair up by its name, and treat a missing `kind` as an older Fenix. |
| `key_scheme()`, `key_for(command)` | API 1.5, no permission needed. How you edit (`KeyScheme::Vim` or `KeyScheme::Standard`, `editor.keys`), and the keys that run a command now, as the key menu writes them -- `gd` with Vim keys and `F12` with standard keys, `SPC g g` or `C-k g g`, yours over Fenix's -- for a hint that says which key to press: `format!("{} on a name opens its page", key_for("code.goto_definition").unwrap_or_default())`. |
| `home(Some(&section))` | Its section on Home; a row picked there → `Event::HomePicked`. |
| `set_setting(key, value)` | One of its own settings changed and saved, as a change on the settings page is: those that read it read it anew (it isn't told, it knows). A folder of its own that the setting names (`folders`) moves: once what it set it in has returned (a command, a timer, a reply, a language server's message), it starts again with the folder given, if it's there -- a folder it names isn't made -- and you're told it now reads that folder. A few times a minute at most, for it and for those that share the folder; past that, when it next starts. A `map` setting reads and writes as JSON, `[["key", "value"], ...]`. |
| `run::spawn(async { ... })` | Work that waits, written as `async`: `run::fetch(req).await`, `run::call(service, payload).await`, `run::sleep(ms).await`. Its `handle` gives each event to `run::deliver(event)` first, which keeps the answers its jobs wait for. |
| `lsp::Servers::handle` | Being a language server for Fenix's languages (`[[contributes.language_servers]]`): Fenix talks LSP to it through `lsp_message`, a project a server, and merges its hover, completion, definition and diagnostics with every other server's. `lsp::LanguageServer` has a method each; `lsp::publish_diagnostics` says a document's problems. |
| `buffer::text`, `buffer::edit`, `buffer::insert`, `buffer::save` | The buffers you edit (`editor = "read"` to read, `"write"` to change): one open on a file, saved or not; changes to it as one undo step; text at your cursor. A file under its folders, or one Fenix gave it, is opened to edit if it isn't; any other full path only while you have it open, and not one sealed (`open_file`). |
| `page::open_beside(kind, title, width)` | A page in a new pane beside the focused one: a preview, a sidebar. |
| `page::focus(page)` | One of its pages or surfaces brought to the pane you're in (and gone from any other pane showing it). |
| `copy_image(png)`, `pasted_image()` | Pictures through the clipboard. |
| `theme()` | The editor theme's colours, to draw in them; `Event::ThemeChanged` when they change. |
| `clock::now()` | The time where you are. Inside the sandbox there's no time zone, so chrono's `Local` is UTC there; `clock` asks Fenix for the offset. |
| `socket::connect(host, port)`, `socket::write`, `socket::close` | A TCP connection to where `permissions.sockets` lets it → `Event::SocketConnected`, `Event::SocketData` (in order), `Event::SocketClosed`. `socket::Inbox` gathers what came, a message at a time. |
| `socket::bind_udp(port)`, `socket::send_to` | A UDP socket: on a port of this machine's its manifest names (`:5000`), or 0 for any, to send from → `Event::Datagram`. |
| `surface::open(kind, title, &options)` | A surface: a pane of pixels it streams. See [Surfaces](#surfaces). |
| `Command::spawn_raw()` | A program whose stdout comes as bytes, `Event::ProcessBytes`: a companion that sends pictures back. |
| `read_file(path)` | A file's bytes: under its folders, or a full path Fenix gave it (`Event::Opened`, `here()`, `explorer_selected()`, a forge's repository). |
| `explorer_selected()` | What's selected in the explorer, with `editor = "read"`. |
| `cursor()` | With `here()` (whenever it's called: in `focus_moved`, `buffer_changed`, a timer): where the cursor was (line, column, from 0, in characters), the selection's range when there's one, and whether `here()`'s text is that selection or the cursor's line. Needs `editor = "read"`. |
| `scratch::open(title, text, language)`, `scratch::text`, `scratch::set`, `scratch::close` | A scratch buffer of its own, in the focused pane: text you edit, highlighted as `language`, never saved nor kept with the session. Its text read back, or replaced as one undo step (not told back); your edits come to `buffer_changed`, its closing to `scratch_closed`. No permission needed. |
| `folder_list(path)` | The files it may read in a folder, a full path: all of one Fenix gave it; in the folder of a file it was given (`Event::Opened`), those it opens itself too (`contributes.opens`) -- the next picture -- which `read_file` and `image::file` then take. Names and sizes, sorted. |
| `decorations::set(buffer, decorations)` | Its decorations of a buffer's text, in place of those it set before (none takes them away): `Decoration::before(at, text, role)` and `::after` -- text drawn before or after the character at `at`, taking room, staying with it as you type there; `::swatch(at, rgb)`, a block of a colour; `::hide(start, end, "••••")`, the text drawn as that except on the cursor's line; `::tint(start, end, shade)`; `::underline(start, end, role)`. Places are (line, column) from 0, in characters. They move with your edits until it sets them again. A file's (`decorations::file(path)`, the buffer open on it) needs `editor = "read"`; one of its scratch buffers' (`TextBuffer::Scratch(id)`), nothing. At most 10,000. |
| `buffer::undo(path)`, `buffer::redo(path)` | The buffer's last change undone, or done again -- yours or its own: a page for a file and the file's text are one buffer, one history. Needs `editor = "write"`. |
| `theme_palette()` | Eight colours of the theme's, distinct and readable on its background: for series in a chart, groups, matches. |
| `play_sound(path)` | A WAV of its own -- in its folder (`sounds/chime.wav`) or under `/data`, at most 8 MiB -- played once, by the system's player, while it carries on. Needs `sound = true`. |
| `pasted_text()` | The clipboard's text, with `clipboard = true`. |
| `project::debug_adapter(languages, Some(&command))` | The debug adapter for those languages in its project (`SPC u u`), in place of Fenix's own; `None` gives them back. The project's own (`.fenix/tools.json`'s `dap`) still wins. See [Language packs](#language-packs). |
| `project::formatter(languages, Some(&command))` | The formatter for those languages in its project: `SPC c F`, and saving with `editor.format_on_save`, run it with the buffer's text on its stdin and take its stdout as the text, when it ends well within 3 seconds; `${file}` in its args is the file's path. It goes before a language server's formatting. |
| `diagnostics::set(path, &problems)` | Its problems in a file, in place of those it gave before, shown with the language servers': `Problem::warning(start, end, message).source("ruff").code("F401")`, places (line, column) from 0 in characters. A file under `/project` or one of its folders, or with `editor = "read"` any full path. At most 10,000; they go when it stops. A linter needs no language server for this. |
| `process::write(id, bytes)`, `process::close_stdin(id)`, `process::kill(id)` | A program it started: bytes for its stdin; its stdin closed, so it reads to its end -- `jq`, a formatter. |
| `scratch::open_beside(title, text, language, width)`, `open_text_beside(...)` | A scratch buffer, or text, in a pane beside the focused one, `width` of it: the same pane each time while it's there. The focus stays. |
| `HttpRequest::get(url).download(path, sha256)` | Its body written to a file under `/tools` or `/data` -- up to 2 GiB -- rather than given back, checked against a SHA-256 when given → `Event::HttpResponse`, its body empty. |
| `tools::set_executable(path)` | A file under `/tools` made one that runs (Linux, macOS). |
| `HttpRequest::get(url).options(HttpOptions::new().timeout(5000).no_redirects().accept_invalid_certs().client_cert(cert, key).proxy("http://proxy:3128").streamed()).send()` | A request made as the options say. Its answer comes to `handle` as `Event::HttpResponse`, with its status, headers, body, final `url` and `timing` (microseconds: `dns`, `connect` and `tls` on https, `first_byte`, `total`); streamed, it comes to `Extension::http_event(id, part)` instead: `HttpPart::Response`, then `HttpPart::Chunk`s as they come and `HttpPart::End`. `http_cancel(id)` gives one up. See [Network](#network). |
| `platform()` | The machine: `os` (`windows`, `linux`, `macos`), `arch` (`x86_64`, `aarch64`), `env` (`gnu`, `musl`, `msvc`, or ""): which release to download. |
| `page::file(page, Some(path))` | The file its page shows now -- after `]` went to the next picture -- for `SPC f o` and the file's `buffer_changed`. |
| `decorations::rules(&[DecorationRule::new(&[".env", ".env.*"], "^\\w+=(.*)$", DecorationLook::Hide("••••".into())).group(1)])` | Decorations Fenix gives a file's buffer itself, from before it's first drawn and as it's edited: where the regular expression matches a line. With `editor = "read"`; at most 64 rules, files up to 4 MiB. |
| `Extension::file_saved(path)` | A file saved, with `contributes.events = ["saved"]`: its full path with `editor = "read"`, else its `/project/...` path. `Event::Saved` still comes, with the name. |
| `buffer::set_language(&buffer, Some("json"))` | A buffer highlighted as a language -- Fenix's, or one a grammar brings (`kotlin`) -- its folds and scopes with it; `None` goes back to what its name says. A file's needs `editor = "read"`; one of its scratch buffers', nothing. A language server still goes by the file's name. |
| `Decoration::swatch(at, rgb).tagged(5)` | A decoration a click on comes back to `Extension::decoration_clicked(buffer, id)`, set with the others by `decorations::set`: a swatch that opens a picker. |
| `Extension::view_changed(views)` | The lines each pane shows of a buffer, `TextView { buffer, pane, first, last }` (from 0, both shown), once they've been still for 100 ms, with `contributes.events = ["view"]`: its scratch buffers', and files' with `editor = "read"`. What to decorate in a long file, without `draw`. |
| `command.run_in_background(name)`, `task::cancel(id)`, `task::show(id)` | A task beside the task pane: several at once, at most 4 of its own, each one's output in a buffer of its own (`*name*`, which `task::show` brings up), its errors not in the quickfix list. `Event::TaskFinished` says how each went. `run_as_task` is still the one task in the task pane. |
| `project::add_language_server(name, languages, Some(&command))` | A language server called `name` in its project, beside the others for those languages -- Fenix's, the project's, other extensions' -- not in place of them: ruff beside basedpyright, ESLint and Tailwind beside typescript-language-server. Completions, problems and code actions are merged. Set again by name, it starts again; `None` takes it away. See [Language packs](#language-packs). |
| `process_id()` | Fenix's own process id -- `std::process::id()` has none to give in the sandbox: what Discord's `SET_ACTIVITY` takes. |
| `project::language_server_settings(name, Some(&json))` | The settings a language server is given when it asks (`workspace/configuration`): `name` is one it added (`project::add_language_server`) or a language, for that language's server; each section asked for (`""` the whole, `tailwindCSS.lint`) comes from the object, null where it has none. Over the project's own `.fenix/lsp/<name>.json`. A server running is told (`workspace/didChangeConfiguration`); `None` takes them away. |
| `Problem::warning(start, end, "unused").fix("Remove the import", edits)` | A problem with its fixes, given with `diagnostics::set`: `SPC c a` on its lines offers them beside the language servers' actions, and previews the one picked as theirs, while the file is as it was when they came. |
| `debug::launches(&[LaunchConfig::launch("app", &["cpp"]).program("/project/build/app").pre_launch_task("cmake: build app")])`, `debug::variable(name, &choices)` | Launches it works out as it runs, offered by `SPC u u` beside its launch files, and `${name}`s it fills in for both: one choice is its value, several are picked as the session starts. See [Language packs](#language-packs). |
| `Extension::task_started(name)` | A task started in the task pane, with `contributes.events = ["tasks"]`; `Event::TaskEnded` still says how it went. With the test explorer on (`tests.enabled`), a run of tests counts as a task too, named `tests: <what ran>` (`tests: src/lib.rs`, `tests: the failed`): an extension that takes every task's end for "the build finished" sees test runs. A listing, and a test's build to debug it, don't count. |
| `secret(key)`, `set_secret(key, Some(value))` | A secret its manifest asks for -- by key, or by pattern (`permissions.secrets = ["http.secret.*"]`) -- read, and kept: in the system's keychain where there's one (Windows' Credential Manager, the macOS Keychain, the Secret Service through `secret-tool` on Linux), else in `settings.toml` as plain text, which its output page says. A password asked for once. Fenix's own tokens (`gitlab.token`) can be read when it asks for them, never written. |
| `prompt_secret(label)` | `prompt`, what's typed shown as dots, kept in no history or log of Fenix's → `Event::Prompted`. |
| `socket::listen(port)` | A port on 127.0.0.1 listened on, one `permissions.listen` lets it take (`"127.0.0.1:0"` for any free one): its id and the port it got, for an OAuth redirect. See [Sockets](#sockets). |
| `Extension::socket_accepted(listener, socket, peer)` | A connection made to one of its ports: a socket of its own from then on, as one it connected. |
| `env_var(name)` | One of Fenix's environment variables `permissions.env` names (`HOME`, `JAVA_*`, `${setting:http.env}`, the names a setting holds): a `.http` file's `$processEnv`. `FENIX_*` (secrets' overrides) never. |
| `project::formatter_keeping_output(languages, Some(&command))` | `project::formatter`, and what it writes is kept when it fails but wrote something: ktlint. |
| `Extension::debug_changed(state)` | A debug session started (`DebugState::Started(DebugSession { id, name, language, parent })`), stopped where it was (`Paused((id, reason))`), ran on (`Resumed(id)`) or ended (`Ended(id)`), with `contributes.events = ["debug"]` -- an adapter's child sessions too, their `parent` the session they came from. |
| `agents::provide(id, Some(&command))` | A coding agent its manifest names (`contributes.agents`), started by `command`: an ACP server on stdio, often in its tools folder. See [Coding agents](#coding-agents). |
| `agents::ask(prompt, agent)` | A coding agent's answer to `prompt`, in a thread of its own, with `permissions.agents`: `agents::Answer { text, stop_reason, agent }`. |
| `Extension::agent_turn_ended(turn)` | A coding agent's turn ended (`AgentTurn { agent, thread, title, root, stop_reason, text }`), with `contributes.events = ["agents"]`. Without `permissions.agents`, `title` and `text` are empty: it hears that a turn ended and how, not what was said. |
| `host::git_state()` | API 1.1. The open project's repository (`GitSummary { branch, head, upstream, ahead, behind, conflicts }`), with `contributes.events = ["git"]`: none outside a repository. Read again at most every two seconds; ask that often to notice a commit (a new `head` on the same branch), a push (`ahead` back to 0) or a conflict. |
| `host::last_task()` | API 1.1. The task that ended last (`TaskResult { name, ok, tests }`), with `contributes.events = ["tasks"]`: `tests` is `Some((passed, failed))` when its output gives them (cargo, pytest, Jest, Vitest, `go test -v`). Call it when `task-ended` comes. A run of tests (the test explorer on) gives the explorer's exact counts, `failed` counting errored tests; one you stopped leaves it as it was. |
| `forge::call`, `forge::branch_answer`, `forge::refresh` | Being a code-review forge for Fenix's Git pages. See [Forges](#forges). |
| `std::fs` | Its own folder, `/data`, kept between runs; its tools folder, `/tools`, when its manifest names a program there; and the project, `/project`, if its permissions say: the one you're in. Open a file in another project and Fenix starts the extension again there, its pages saved and opened again (`page_state`, `page_restore`), so keep in a page's state what it needs: a language pack for that project at once, any other the next time it's used there (a command, a page, a service, its language server). Until then it runs on in the project it started in, and isn't told what you do in the other (`focus_moved`, `file_saved`, `buffer_changed` of a file, `view_changed`); come back first and it carries on. |

## Drawing over the editor

With `draw = "over"` in its permissions, an extension draws in **layers**
over (or behind) the text: frames of its own sprite sheets, or its own 3D
models, placed by anchors, which Fenix animates. It decides what happens;
Fenix draws every frame.

```rust
use fenix_extension_api::{layer, Anchor, Ease, Item, LayerLevel, Place};

let sheet = layer::sheet("sprites/cat.png", (16, 16))?;   // a PNG in its folder
let pets = layer::open(LayerLevel::AboveText)?;
let floor = |x| Place::new(Anchor::Modeline, x, 0.0);     // the modeline's top edge
layer::set(pets, &[Item::new(1, sheet, 2, floor(4.0))
    .frames(&[2, 3], 8)                                   // walking, 8 a second
    .size(1.5)                                            // lines tall
    .glide(floor(30.0), 3000)                             // there in 3 s
    .ease(Ease::Smooth)                                   // starting and stopping gently
    .clickable()]);
```

A **model** is a binary glTF (`.glb`, its textures inside it, at most
4 MiB) with a skeleton and named clips. Fenix plays the clip an item
names, blends into the next when it changes, and turns it smoothly to
the yaw it's given; it's drawn toon-shaded and outlined, lit by the
theme's colours.

```rust
use fenix_extension_api::{layer, Item, Pose, Style};

let cat = layer::model("models/cat.glb")?;               // its clips, and how long each is
let pose = Pose::new(cat.id, "walk").yaw(90.0)           // facing right
    .style(Style::Pixel)                                  // chunky, to sit with pixel art
    .part("hat");                                         // wearing its node `opt:hat`
layer::set(pets, &[Item::model(1, pose, floor(4.0))
    .size(2.0)                                            // lines tall
    .redraws(12)                                          // posed 12 times a second
    .glide(floor(30.0), 3000)
    .ease(Ease::Smooth)]);
```

- **Levels**: `BelowText`, `AboveText` (under Fenix's popups), `AbovePopups`.
  The caret always draws over them.
- **Anchors**: the window, the modeline, a pane (by `Event::Layout`'s id),
  a cell of a pane's text (scrolls with it, hidden off screen), the caret.
  A place is in cells from the anchor, to the item's foot: a sheet's bottom
  left, the middle of where a model stands.
- **Items** are given whole on each `layer::set`. One given again keeps its
  clocks: its glide unless the glide (or `at`) changed, its frames unless
  they changed, and a model's clip unless it names another. Fenix scales a
  sheet by whole pixels, nearest-pixel, as near the item's `size` as that
  goes.
- **Glides** ease (`Ease::Linear`, `Smooth`, `Out`, `In`, `Spring`) and can
  bow up into an arc (`.arc(lines)`): a hop, a throw.
- **Models**: `Pose` names the clip (`""` stands it at rest), whether it
  plays `once` and holds its last frame, its `speed`, `yaw` (0 faces you,
  90 faces right), `style` (`Smooth`, or `Pixel`: drawn small and scaled up
  nearest-pixel), the optional parts it wears (nodes named `opt:<name>`),
  a `tint` and a `glow`. An item's `fps` is how often its pose is drawn
  again (0, every frame).
- **Events**: `Layout` (the window, the modeline's row, the panes and the
  caret, in cells) when it changes; `Arrived` when a glide ends;
  `LayerClicked` for a `clickable` item (other clicks go through). Nothing
  redraws for a layer unless something on it moves; while something glides
  it's drawn at the display's own rate. With animations off, glides jump to
  their end, frames hold, and models stand at their clip's start.

## Surfaces

A **surface** is a page whose content is pixels it streams: a remote
desktop, rendered PDF pages. It's one of its pages in all else: its tab
and title (`surface::retitle`), `page::close`, `page_state` and
`page_restore`, `Event::PageShown`.

```rust
use fenix_extension_api::{surface, SurfaceOptions, SurfaceScale};

let screen = surface::open("vm", "VNC: build-vm", &SurfaceOptions::new()
    .capture()                                  // every key, pressed and let go
    .scale(SurfaceScale::Stretch))?;            // fill the pane
// Event::SurfaceResized(size): the pane is size.width x size.height pixels.
surface::resize(screen, 1920, 1080)?;
surface::write(screen, x, y, w, h, &bgra)?;     // a rectangle, BGRA
surface::copy(screen, 0, 40, 1920, 1040, 0, 0)?; // scrolled up 40 pixels
surface::present(screen);                       // shown, as one frame
```

- **Pixels** are BGRA, row after row, at most 4096 x 4096. What it writes
  goes to a buffer Fenix shares with its worker. `present` shows what
  changed, all at once. Until then the pane shows the last frame whole.
  `surface::Frame` draws a whole frame in its own memory and shows it.
  `page::close` lets go of them: a surface opened again in its place (to
  show it in another pane) is a new one, drawn afresh. `page::focus`
  brings one to the pane you're in instead, as it is.
- **The session**: a surface is kept with it as a page is
  (`page_state`), asked again as it changes. In `page_restore`, a
  surface it opens takes the restored page's place: its tab and pane.
- **Scale**: `Fit` keeps its shape, at the top left. `Stretch` fills the
  pane. `None` draws a pixel for a pixel, and what doesn't fit is cut.
  Whichever it is, the pointer comes in the surface's own pixels.
- **Input** comes to `surface_input`:
  - `SurfaceInput::Key`: a character or a named key, down or up, with
    Ctrl, Alt and the Windows key.
  - `Pointer`: where it is and which buttons are held (1, 2, 4). It's
    told when a button changes, and on moves while one is held, or always
    while it has the keyboard.
  - `Wheel`: lines, up is more than 0.
  - `Capture(bool)`: it took the keyboard, or gave it back.
- **The keyboard**: a surface that captures it, focused, has every key
  until Ctrl+\ gives them back; a click takes them again. Fenix hides its
  own pointer then. A surface that doesn't capture it has a page's keys:
  Space is the leader, `:` the command line, `Ctrl+W` the windows, `q`
  closes it, and every other key is its own (presses only).
- **Over it**: `surface::cursor(Some(&image))` draws the pointer's
  picture where the pointer is (a remote desktop's own).
  `surface::marks(&[SurfaceMark::new(x, y, w, h, Role::Accent)])` tints
  boxes over it: a selection, search matches.

## Sockets

With `permissions.sockets`, an extension opens TCP connections, and UDP
sockets:

```toml
[permissions]
sockets = [
  "${setting:vnc.hosts}",   # the addresses a setting holds: a host:port,
                            # a list's, a table's rows (a host field, then
                            # a port field), tcp:// udp:// nats:// URLs
  "*:5900-5999",            # any host, these ports
  "tcp://*.example.com:443",
  "udp://:5000",            # this machine's UDP port 5000, to listen on
]
```

Nothing waits: `socket::connect` returns its id at once, and the rest
comes as events. A socket's reader stops when it's 8 MiB ahead of the
extension, until the extension catches up. Its sockets close when it
stops.

TLS: `socket::connect_tls(host, port, &TlsOptions::new())` is
connected once the handshake's done; `socket::start_tls(socket, &tls)`
starts it on a socket already talking -- PostgreSQL's `SSLRequest`,
MySQL's -- once the server said yes, and `Event::SocketConnected` comes
again when it's done. What's read and written is the plain text either
way. The server's certificate is checked against the system's;
`.pin(pem)` takes a server's own as it is, `.accept_invalid()` any, and
`.server_name(name)` checks it for another name. `.client_cert(cert,
key)` gives one, PEM.

Local sockets: `socket::ipc(name)` connects to a program on
this machine -- a named pipe on Windows (`\\.\pipe\<name>`), a Unix
socket on Linux and macOS (a path, or a name in `$XDG_RUNTIME_DIR`,
`$TMPDIR` or `/tmp`) -- by a name `permissions.ipc` lists, and is a
socket as a TCP one is from then on:

```toml
[permissions]
ipc = ["discord-ipc-*", "${setting:obs.socket}"]
```

Listening: `socket::listen(port)` takes a port of this machine's
loopback, 127.0.0.1 -- one `permissions.listen` names, or 0 for any free
one -- and gives back its id and the port it got. Each connection made
to it comes to `Extension::socket_accepted(listener, socket, peer)`, a
socket as a TCP one is from then on; `socket::close(listener)` stops it.
An OAuth sign-in's redirect, `http://127.0.0.1:<port>/callback`:

```toml
[permissions]
listen = ["127.0.0.1:0"]       # or a port, a range: 127.0.0.1:8400-8410
```

## Network

`permissions.network` names the hosts it may reach: `api.example.com`,
`*.example.com`, `${setting:key}` (the host of the URL a setting
holds), or `*` for any, which the store shows as "Reach any host on the
internet". A redirect is followed only to a host it may reach.

`HttpRequest::send` gives the answer whole to `handle`
(`Event::HttpResponse`), with where it ended up and how long each part
took. `.options(...)` sets a timeout, redirects or not, a certificate
that doesn't check out, a client certificate, an HTTP proxy (a host it
may reach); streamed, what comes goes to `Extension::http_event`
instead -- the answer, then its body as it comes (server-sent events, a
big body), each part read as the extension takes them.

## Language servers by file pattern, and files it opens

A language server it is can serve files by pattern as well as by
language: files Fenix has no language for (a MIB's `*.dat` tables), or
any file at all. A pattern with no `/` is matched against the file's
name; one with a `/` against its path below the project. A file that
isn't one of Fenix's languages is opened to it with the server's name as
its `languageId`.

```toml
[[contributes.language_servers]]
name = "mib"
languages = ["tcl"]            # Fenix's languages, as before
files = ["*.dat", "mib/**/*.txt"]
```

`contributes.opens` lists the files it opens itself, in place of a text
buffer (`opens = ["*.pdf"]`). Opening one (the explorer, the picker,
`:e`, the command line, a picture in Markdown's reading view) tells it
with `Event::Opened(path)`, and it may read that file. The page it opens
or brings forward then (`page::open`, `page::focus`, a surface) is that
file's: `SPC f o` (`file.open_as_text`) goes from it to the file's text,
and back. `open_file` on a file it opens itself opens its text: a file
it was given and can't show, declined.

`contributes.magic` says what a file it opens starts with, by
its pattern in `opens`: one that doesn't start so opens as text, never
reaching it -- a `.db` that isn't SQLite. Its text, or bytes in hex
after `hex:`:

```toml
[contributes]
opens = ["*.db", "*.sqlite"]

[contributes.magic]
"*.db" = "SQLite format 3"
"*.sqlite" = "hex:53 51 4c 69 74 65"
```

The page and the file's text are one: what it changes through
`buffer::edit` is in the buffer `SPC f o` shows, with yours, in one undo
history (`buffer::undo`, `buffer::redo` from the page: Ctrl+Z through
`page_key_press`); and its page hears `buffer_changed` for the file
without asking for `changed`.

The files it was given are kept with its pages in the session and given
again when they come back -- after a restart, or in another project -- so
a picture from outside the project shows again.

## Language packs

A language pack is a bundle that makes one language work out of the
box: data, and a small code extension. What each part is:

| Part | How |
|---|---|
| File types and the server | `languages/*.toml` (data): `language`, `extensions`, `filenames`, `server`. Or, from code, `project::language_server` once it has found or installed one; more beside it, `project::add_language_server`. |
| A grammar Fenix doesn't have | `languages/*.toml` names one, compiled to WebAssembly, in the extension's folder, below. |
| Snippets, project templates, keys | `snippets/`, `templates/`, `keymaps/` (data), as an extension of data has them. |
| Launch configurations | `launch/*.toml` (data), below; and those it works out as it runs, `debug::launches`. |
| Lessons | `tutorial/*.toml` (data): lessons for the tutorial (`SPC h T`), each a practice text and steps checked by what came of them -- the text, the cursor, the page or picker in front. Your pages are `page = "<your id>/<kind>"` (the Review extension's `fenix.review/new-request`); a lesson's `track` is its section, listed after Fenix's own. The format is Fenix's own lessons' (`crates/fenix-gui/tutorial/`, `src/tutorial.rs`). |
| The debug adapter | `project::debug_adapter(&["python"], Some(&command))`; one that talks over a socket, `project::debug_adapter_connect`, below. Both run it with the command's `env`. |
| A server's settings | `project::language_server_settings("eslint", Some(&json))`: what it's given when it asks. A project's own are `.fenix/lsp/<name>.json`. |
| A formatter | `project::formatter(&["go"], Some(&Command::new("gofmt")))`: Fenix runs it, so the text never passes through the extension. |
| A linter | Run it (on `file_saved`, which gives the file's path; or on `buffer_changed`) and `diagnostics::set` what it found. Or be a language server, or set one that lints (ruff's). |
| Tasks | `project::tasks`: build, test, run, lint. |
| Checks | `project::doctor`, a fix row running one of its commands (`.fix("install pyright", "python.install-server")`), which can install it -- `run_as_task` for a package manager, or a download, below. The servers, adapters and formatters it set are checked there too, found or not. |

### Project kinds

A pack says what kind of project it knows (Fenix 1.6), so a Java project
is a `JAVA` project in the hub, on Home, in the modeline, the doctor and
the settings page, as a Rust one is `RS`:

```toml
[[contributes.project_kinds]]
id = "java"                     # what kind = "java" and templates say
name = "Java"                   # the settings page, the doctor, the explorer
tag = "JAVA"                    # in front of a project: 1 to 4 of A-Z 0-9 + # .
color = "keyword"               # a theme role, below; constant when left out
markers = ["pom.xml", "build.gradle", "build.gradle.kts"]
main = ["src/main/java/Main.java"]
```

- **Detection** is a file existing at the project's top, nothing more:
  no code of the extension runs, and no file is opened (a kind that
  can't be told from names, Flutter's, is declared by the project). A
  project's kind is the one it declares (`[project] kind`), else Fenix's
  own detection exactly as without packs -- an Arduino sketch, Rust,
  Python, Go, JavaScript, C/C++, Tcl -- and only for a folder none of
  those name: the markers packs add to Fenix's kinds, in that order,
  then the packs' own kinds (the machine's extensions first, then
  yours, each by id; each one's in its order), else Other. A pack never
  changes the kind of a project Fenix recognises: a Rails app with a
  `package.json` stays JavaScript unless it declares `kind = "ruby"`.
- **Markers** are file names at the top: at most 16, each 1 to 64 bytes,
  no `/`, `\`, `:`, `..`, `*`, `?`, `[`, `]` or control character, not
  ending in `.` or a space, not a Windows device's name (`CON`, `PRN`,
  `AUX`, `NUL`, `COM1`-`COM9`, `LPT1`-`LPT9`, with or without an
  extension), not `.fenix` in any case. `{folder}` (at most once, no
  other braces) is the folder's own name: `{folder}.csproj`. One of
  Fenix's own markers (`Cargo.toml`, `pyproject.toml`, `setup.py`,
  `requirements.txt`, `uv.lock`, `go.mod`, `package.json`,
  `CMakeLists.txt`, `library.properties`, `sketch.yaml`, `{folder}.ino`,
  `{folder}.pde`, `pkgIndex.tcl`, `.git`, `.projectile`, in any case) is
  left out, and said. A kind with none is only ever declared (Kotlin:
  its projects' files are Java's). A kind's markers also find a
  project's top where nothing of Fenix's is above it, as a context's do
  -- never inside a repository, where the repository is the project, and
  never your home folder, a folder above it or a drive's root.
- **`main`**: at most 8 paths below the project, `/` between parts, none
  empty, `..`, with a `:`, a device's name or ending in `.` or a space;
  `{folder}` allowed: what opening the project lands on when you've had
  none of it open, the first that exists -- and only if it's inside the
  project once links are followed.
- **`id`**: 1 to 24 characters, `a-z` first, then `a-z 0-9 - _`. Not
  `other`, `monorepo`, or another name Fenix reads as one of its own
  (`py`, `uv`, `ino`, `sketch`, `rs`, `c++`, `c`, `cmake`, `js`, `ts`,
  `javascript`, `typescript`, `mib`). One of Fenix's ids (`python`,
  `arduino`, `rust`, `tcl`, `cpp`, `node`, `go`) adds its markers to
  Fenix's kind, counted only where Fenix's own markers name nothing, and
  nothing else: its `name`, `tag`, `color` and `main` are ignored, and
  the Extensions page says so. Several packs may add markers to one of
  Fenix's.
- **`name`**: 1 to 32 characters, at least one neither whitespace nor
  invisible, none invisible (control characters, Unicode's format
  characters: zero-width spaces and joiners, bidirectional controls,
  the byte-order mark), and not one of Fenix's kinds' names (Python,
  Arduino, Rust, Tcl, C/C++, JavaScript, Go, Monorepo, Project, in any
  case). **`tag`**: 1 to 4 of `A-Z 0-9 + # .`, at least one letter, not
  one of Fenix's (`PY`, `INO`, `RS`, `TCL`, `C++`, `JS`, `GO`, `MONO`,
  `DIR`). **`color`**: `keyword`, `string`, `function`, `type`,
  `number`, `constant`, `attribute` or `variable` -- the theme's own
  syntax colours, so a tag reads on every theme.
- At most 8 kinds to an extension. A kind that breaks a rule is left
  out, and its extension's details on the Extensions page say which
  and why; the extension loads as before. An id another extension
  declared first (by the order above) is that one's: yours is left out,
  and said. Fenix takes at most 256 kinds and 256 distinct markers from
  every extension together.
- **No API**: Fenix reads the section, the extension's code never does.
  A pack declaring kinds keeps `api = "1.5"`, and Fenix 1.5 and earlier
  ignore the section. A template naming the pack's kind, though, is
  refused by Fenix 1.5: such a pack needs `fenix = ">=1.6"`. A project
  made from a template naming a kind that isn't Fenix's declares it in
  its `.fenix/settings.toml`, unless its files already make it that
  kind.
- A project that declares a kind no installed extension knows keeps the
  declaration as written, and is otherwise what its files make it,
  until a pack declaring that kind is installed.

A launch file is one configuration, offered by `SPC u u` in a project
that has no launch configuration of its own (`.fenix/tools.json`'s
`launch`), for the language you're in:

```toml
name = "Python: current file"
languages = ["python"]       # Fenix's names
request = "launch"           # or "attach"
program = "${file}"          # the file you're in when it's left out;
                             # false sends none
args = []
cwd = "${project}"
env = { PYTHONUNBUFFERED = "1" }
preLaunchTask = "build"      # run first, by its name in the task picker;
                             # the session starts once it succeeds

[attributes]                 # the rest of what the adapter takes
justMyCode = true
```

`${file}`, `${fileDir}` and `${project}` in its strings are the file
you're in, its folder and the project's; `${module}` is the file
as a dotted module of the project's (`pkg/cli/main.py` is
`pkg.cli.main`, a package's `__init__.py` the package). A launch that
leaves `program` out sends none when its attributes say what runs
another way -- debugpy's `module` or `code`:

```toml
name = "Python: module"
languages = ["python"]
[attributes]
module = "${module}"
```

An attach names no program
unless it says one; what to attach to goes in `attributes`
(`processId`, `port`).

`${pickProcess}` is a process of this machine's, picked as the
session starts (its id), and any other `${name}` a variable an
extension fills in, `debug::variable(name, &choices)`: with one choice,
its value; with several, picked. A value that's only a variable and
filled with a whole number is sent as a number:

```toml
name = "Go: attach"
languages = ["go"]
request = "attach"
[attributes]
mode = "local"
processId = "${pickProcess}"
```

What a launch file can't know -- a CMake project's targets, a Cargo
workspace's binaries -- it gives as it runs, the same fields as a launch
file's (`program` none sends none):

```rust
let targets: Vec<LaunchConfig> = self.targets.iter().map(|t| {
    LaunchConfig::launch(&format!("CMake: {t}"), &["c", "cpp"])
        .program(&format!("/project/build/{t}"))
        .attributes(&serde_json::json!({"type": "lldb"}))
        .pre_launch_task(&format!("cmake: build {t}"))
}).collect();
debug::launches(&targets)?;
```

A path under `/project`, `/data` or `/tools` in a launch's `program` or
`cwd` is the full path Fenix has for it.

An adapter that runs each program in a child session asks Fenix for one
(DAP's `startDebugging`, as js-debug does) and gets it: a
connection of its own -- another to the same port over a socket, the
program started again on stdio -- launched or attached with the
configuration it gave. It shows under the session it came from in the
Call Stack pane; its stops, stepping and watches are its own. The
project's own launch (`.fenix/tools.json`'s `launch`) takes `"program":
false` and `"preLaunchTask"` too. The adapter talks DAP over its stdin and stdout,
or, given with `project::debug_adapter_connect`, over a socket:
Fenix starts it and connects to 127.0.0.1 at the port -- 0 for one
Fenix picks, which `${port}` in its args is -- as soon as it listens
(within 10 seconds). With no command, it connects to one already
running there, a port `permissions.sockets` lets it reach.

```rust
// js-debug's server, and CodeLLDB's.
project::debug_adapter_connect(&["javascript", "typescript"], Some(&Command::new("node").args(["${tools}/js-debug/src/dapDebugServer.js", "${port}", "127.0.0.1"])), 0)?;
project::debug_adapter_connect(&["rust", "cpp"], Some(&Command::new("/tools/codelldb/adapter/codelldb").args(["--port", "${port}"])), 0)?;
```

A language file's `filenames` may be patterns: `filenames =
[".env", ".env.*"]`.

A language Fenix doesn't highlight comes with its grammar: a
tree-sitter grammar compiled to WebAssembly (`tree-sitter build --wasm`
in the grammar's folder), in the extension's own folder, and its queries
from `queries/<language>/` there:

```toml
# languages/kotlin.toml
language = "kotlin"
grammar = "grammars/tree-sitter-kotlin.wasm"
extensions = ["kt", "kts"]
server = "kotlin-language-server"
# symbol = "kotlin"          # what it exports is tree_sitter_<symbol>; by
#                            # default the file's name, `tree-sitter-` off
# queries = "queries/kotlin" # the default
```

`highlights.scm` colours it, by the same capture names Fenix's own
grammars use (`keyword`, `string`, `function`); `folds.scm`'s `@fold`s
are what folds, and are the scopes `SPC c s` and the breadcrumbs list;
`indents.scm`'s `@indent` (or `@indent.begin`) makes Enter indent a
level more inside one that starts on the cursor's line. `injections.scm`
isn't read: Fenix doesn't highlight one language inside another. The
language's name is new -- not one of Fenix's -- and other language files,
and `buffer::set_language`, may then use it. The grammar's code runs in
tree-sitter's own WebAssembly sandbox, with nothing but the text it's
given; it's compiled the first time a file of it is opened. A grammar of
language ABI 13 to 15 loads (tree-sitter 0.26's).

A language file's `comment` is what starts a line comment in
its language, for `gcc`: `comment = "//"`.

`find_program` takes a hint `${setting:key}`: the path one of its
settings holds -- the interpreter you chose -- looked at first. A hint
`./gradlew` is the project's own wrapper, looked at before
`PATH`, and on Windows `gradlew.bat` is found for it. `${data}` in a
command's args and env is its own folder's full path, as
`${tools}` is its tools folder's: a server's workspace folder
(`-data ${data}/workspace`).

Its tools folder, `/tools`, is where it installs a server or an adapter:
a folder of Fenix's tools folder (`<tools>/<id>`, on this machine only,
never synced), there when `permissions.process` names a program in it.
A program there runs by its path, as one under `/data` does:

```toml
[permissions]
process = ["/tools/*", "pyright-langserver", "node"]
network = ["github.com", "objects.githubusercontent.com"]
```

```rust
// Fetched, checked, unpacked (in the extension: zip, tar.gz), made to
// run, found and used.
HttpRequest::get(url).download("/tools/dl/server.tar.gz", Some(sha256))?;
// ... on Event::HttpResponse: unpack into /tools/server/ with std::fs
tools::set_executable("/tools/server/bin/server")?;
let found = find_program("server", &["/tools/server/bin"]);
project::language_server(&["python"], Some(&Command::new("/tools/server/bin/server")))?;
// A script a program there runs: `${tools}` in args is the folder.
Command::new("node").arg("${tools}/js-debug/src/dapDebugServer.js");
```

`find_program` looks in its tools folder too, a few folders down, so a
release that unpacks into a versioned folder is found.

## Test providers

API 1.6. Fenix's test explorer lists a project's tests before anything
has run, runs one, a file, a group, the failed or all of them, and shows
each result as it ends: on its page, in the gutter, after the test's
line, and as a problem at the assertion. The page, the results, the
keys, stopping a run and the debugger's hand-off are Fenix's. What a
language pack gives is how its runner finds, runs and reports tests: it
is a **test provider**.

A provider never starts a run itself. Fenix asks it what to run and gets
commands back; Fenix runs them (killing a step's whole process tree when
it's stopped, on Windows as on Linux) and gives the provider their
output, a batch of lines at a time, and the provider says what it read.
The explorer that calls a provider is being built in the nightly: a
provider can be written and tested against the API now.

```toml
[engine]
fenix = ">=1.6, <2"
api = "1.6"                    # test providers need 1.6

[[contributes.test_providers]]
id = "rust"                    # its own name (rust, for fenix.rust), or one
                               # starting with it: rust.nextest
name = "cargo test"            # shown until tests::provider says otherwise
languages = ["rust"]           # open files of these are scanned, and their
                               # tests run from any door
markers = ["Cargo.toml"]       # projects it serves: one holding one of these
                               # at its top
scan = ["src/**/*.rs", "tests/**/*.rs"]
                               # files scanned when they aren't open: names
                               # or paths below the project; none: only open
                               # files and its listing
```

A provider needs `languages`, `markers` or both; `scan` is optional, and
its walk leaves out what the project ignores (`.gitignore`, hidden
folders), so `test_*.py` is enough. Its commands are held to
`permissions.process` as `spawn`'s are, and it reads the project with
`filesystem = "project-read"`: nothing new to ask for. It's started as
a pack's other contributions start it, and when the tests page opens in
a project its markers match.

Fenix calls five methods of `Extension` for it, each with the provider's
`id` (`fenix_extension_api::tests` has the types; a crate with a `mod
tests` of its own imports them by name, `use
fenix_extension_api::tests::{Found, Report}`, or the module under another
name, `use fenix_extension_api::tests as provider`):

| Method | When | What it returns |
|---|---|---|
| `tests_scan(provider, path, text)` | a file of its languages is opened, 500 ms after typing pauses, saved; its `scan` files when it starts in a project | the tests in that text, read and nothing run: `Vec<Found>`. It replaces that file's last scan. |
| `tests_plan(provider, run, ask)` | a listing (`Ask::Discover`: every test its runner can find), or a run (`Ask::Run(found)`, `Ask::RunAll`) | a `Plan`: its `Step`s in order, each a `Command`, a `label`, the ids it `covers`, the files under `/data` it `needs`; `list_after` when its listing is cheap once this has run (cargo's `--list` after `cargo test`). Or `Err(why)`. |
| `tests_read(provider, run, step, lines)` | each batch of a step's output, in order | what it read: `Vec<Report>`. |
| `tests_step_ended(provider, run, step, end)` | once for every step, after its last line: `StepEnd::Exited(code)`, `Stopped`, `TimedOut`, `Failed(why)` (`Stopped` too for one that never started) | what its reader still had. |
| `tests_launch(provider, run, test)` | a test is to be debugged | `Launch::Launch(config)`, a launch as `debug::launches` gives one; or `Launch::BuildFirst(plan)`, a build read as a run is, after which it's asked once more. Or `Err(why)`. The build runs as run `run`: its steps' calls carry it, and so does the second `tests_launch`. |

- **A `Found`** is a test or a group: an `id` of the provider's own --
  the same in what it scans, lists and reads from a run (`orbit/lib
  tests::adds`, pytest's node id) -- its `parent` by id, a `label`, a
  `Kind` (`Group`, `File`, `Suite`, `Test`, `Case`), its `path`, `line`
  and `end_line` (from 0), `skip` when its source leaves it out,
  `template` when its cases are only found by running it, and `data` of
  its own, never shown and given back as it was wherever Fenix gives the
  node back (`Ask::Run`, `tests_launch`). A scan's path is the
  project's (`/project/<path>`, or relative to it); a report's may be
  relative to its step's `cwd`, or a full path. Fenix matches by id
  alone, and never by name: a case of a template it recognises is the
  provider's to report, as a `Found` with the template as `parent`,
  before its result.
- **An `Ask::Run`** holds the nodes picked, as Fenix has them, in the
  page's order, and after each `File` or `Suite` its *fill-in*: every
  node Fenix has under it, suites included, so a runner whose filter is
  a substring can name them exactly. A `Group` (a target, a package) is
  asked as itself. A fill-in is whole or left out: the ask is at most
  10,000 records, the nodes picked counted first, then each fill-in in
  the page's order while it fits (a later, smaller one may still fit).
  A `File` or `Suite` with nothing after it is run by the runner's own
  filter for it, which runs at least what's under it. To tell a fill-in
  from the next node picked, look at `parent`: **a record whose
  `parent` is the id of a record in the ask is part of a fill-in; one
  whose `parent` isn't was picked**. No id needs reading.
- **A `Report`** is `Found` (from a listing, or found in a run),
  `Started(id)`, `Ended` (its `Outcome`: `Passed`, `Failed`, `Skipped`,
  `Errored`; `duration_ms`, a one-line `message`, the place `at` it
  failed, and all its `text`), `Output` (what a test printed, or the
  run with no id), `Broken` (what didn't build or load: never a test's
  failure) or `Crashed` (a process died, and what it held: what's under
  its `id` and has no result in the run yet is errored). Fenix applies
  them in order; a test's last `Ended` in a run is its result.
- **A step's `covers`**: a group's, file's or suite's id stands for all
  under it. Empty, it claims nothing: what of the ask no step names is
  judged when the plan's last step has ended. A plan of no steps has its
  whole ask judged at once: each test without a result is errored "the
  run ended without a result for it". A step Fenix couldn't start ends
  `StepEnd::Failed(why)`, its tests errored with why, and the plan goes
  on to its next step.
- **`Broken` and `Crashed`** error what's under their `id` -- all the
  step covers when it's `None`, or names a node Fenix doesn't have --
  that has **no result in this run yet**: a test that ended earlier, in
  this step or another, keeps its result. A later `Ended` replaces the
  error. A template whose cases have results needs no `Ended` of its
  own: it isn't counted, and its row shows its cases' state; report one
  only when the runner gives one (Go's parent test).
- **`tests::provider(id, runner, problem)`** says what the provider is
  in this project: the runner it found (`cargo nextest`), and why it
  can't run tests here when it can't (`pytest isn't installed in
  .venv`). `runner` "" and no problem: it has nothing to run in this
  project, and isn't shown or asked there. A call that changes what Fenix
  had lists the tests again; one that doesn't changes nothing. Fenix
  keeps it for the project until Fenix exits, across the extension
  starting again; call it at each start all the same, and on a change.

**What Fenix gives back.** A node in an `Ask::Run`, and the `test` given
to `tests_launch`, is the node as Fenix has it, merged from its scan,
its listing and a run (in that order of preference):

- its `path` is `/project/<path>` with `/` for a file of the project,
  whatever form it came in (relative, `\`, a full path), and a full path
  for one outside it; its `line` and `end_line` come with that path, from
  the first of the three that gives a path or a line -- a scan's may be
  of text not yet saved;
- its `parent` is the one Fenix put it under: `None` for one Fenix put
  at the top because its parent was never found;
- its `data` is as the provider gave it, or `None`: one over 4 KiB isn't
  kept, nor any past 16 MiB of the provider's, nor across a restart
  until a scan, a listing or a run gives it again, nor when only a source
  that gave none still has the node. A provider names a node by its `id`
  when its `data` is `None`, so an id of 1 KiB or less must be enough to
  run it;
- its `id` is cut when it was over 1 KiB (below). Fenix never gives a
  node whose id was cut and whose `data` isn't kept for itself: an ask
  has its nearest ancestor that can be named instead, a fill-in holding
  one is left out, and it isn't debugged.

**An id over 1 KiB** is cut the same way wherever it comes -- a scan, a
listing, a report's id, a `parent`, a step's `covers` -- so it still
matches, and two that share their first KiB stay two. A provider that
compares the ids Fenix gives back with its own cuts its own the same
way:

1. An id of at most 1,024 bytes (UTF-8) is as it is.
2. Otherwise: take its first 1,007 bytes, moved back to the start of a
   character if that falls inside one; then `#`; then the FNV-1a 64-bit
   hash of the whole id's bytes (offset basis `0xcbf29ce484222325`, prime
   `0x100000001b3`: for each byte, xor then multiply, wrapping) as 16
   lowercase hex digits. The result is 1,021 to 1,024 bytes; cutting it
   again changes nothing.

| The id | Its length | Cut, it ends with |
|---|---|---|
| `a` × 1,023 | 1,023 | not cut |
| `a` × 1,024 | 1,024 | not cut |
| `a` × 1,025 | 1,025 | `#6a424025ce84288c` (1,024 in all) |
| `é` × 600 | 1,200 | `#0e3ffe7c6421a045` (its prefix 1,006 bytes, 1,023 in all) |
| `a` then `😀` × 300 | 1,201 | `#2056db1222d21dec` (its prefix 1,005 bytes, 1,022 in all) |
| `tests/test_x.py::test_cases[`, `a` × 1,100, `-one]` | 1,133 | `#589a673077e12368` |
| the same with `-two]` | 1,133 | `#a9074c8a277a3a36` |

The empty string's hash is `cbf29ce484222325`, `a`'s `af63dc4c8601ec8c`.

**A scan's answer** replaces the file's last one: what it leaves out
goes from the file, and an empty answer drops all the file's tests (a
test that comes back keeps its result, shown stale). A scanner that
can't read half-typed text should answer what it last read well from
that file, not nothing.

What Fenix promises: calls come one at a time, as its other calls do,
with its deadline (`limits.call_ms`). Run ids are unique while Fenix
runs, a listing's too. For each step, `tests_read` in output order, then
exactly one `tests_step_ended`; step *n* + 1's first call comes after
step *n*'s end. Lines are UTF-8 (what wasn't is U+FFFD), with colour
codes and a trailing `\r` taken out; a line past 64 KiB comes in pieces,
each but the last `cut`, each piece's rest the next line *of the same
stream* (a line of the other stream, and a call's end, may come
between); a line of 64 KiB or less, at a stream's end too, is never
`cut`. Fenix never calls on a timer: a step that
prints nothing is waiting. A stop kills the step's tree at once; a call
under way ends and its reports count; then `tests_step_ended(Stopped)`.
An instance is only ever asked about its own project.

What a provider may not do:

- run a shell: a step's program is one its manifest lists, run as it is
  (`sh`, `cmd` or `pwsh` only if it lists them, and the store shows it);
- name another provider's ids, or report for a run that isn't its own;
- take more than a few milliseconds a call: a call holds a batch, never
  a whole run. Work that takes longer is a step.

The limits, both ways. A string over its limit is cut and a list's rest
left out, said once on its output page (`SPC h l`); a `data` over its
limit isn't kept. Only a step fails instead: one whose command line is
over its limit, or whose `needs` aren't there when it would start.

| What | At most |
|---|---|
| A call's answer, in all | 16 MiB |
| `tests_scan`'s answer | 10,000 `Found` |
| A `Found` | `id` and `parent` 1 KiB, cut as above; `label` 256 characters; `path` 4 KiB; `skip` 1 KiB; `data` 4 KiB (one over isn't kept) |
| An `Ask::Run` (Fenix's) | 10,000 records |
| A `Plan` | 256 steps; 10,000 ids in all its `covers`; 32 `needs` a step, each a file's path under `/data` with `/` of at most 4 KiB (one that isn't fails its step), 16 MiB of files in all |
| A step's `command` | its command line as Windows quotes it 32,766 characters, on every platform (a `.cmd` or `.bat` on Windows, 8,191): split a long selection into steps; its `env` 64 KiB; its `label` 256 characters |
| A `tests_read` (Fenix's) | 512 lines and 256 KiB |
| Reports | 10,000 a call; `message` 4 KiB; `text` and an `Output`'s text 64 KiB, their ends kept; a place's `path` 4 KiB |
| `tests_plan`'s and `tests_launch`'s `Err` | 4 KiB |
| A launch | 1 MiB, its attributes included: one over isn't started |
| `tests::provider` | `runner` 256 characters; `problem` 4 KiB |

A made-up runner, `fake-test-runner`, that marks tests with `# test
name` and says `PASS name` or `FAIL name message`:

```rust
use fenix_extension_api::tests::{Ask, Ended, Found, Kind, Line, Outcome, Plan, Report, Step, StepEnd};
use fenix_extension_api::{export, Command, Extension};

#[derive(Default)]
struct Pack;

impl Extension for Pack {
    fn tests_scan(&mut self, _provider: &str, path: &str, text: &str) -> Vec<Found> {
        let file = path.trim_start_matches("/project/").to_string();
        let mut found = vec![Found { id: file.clone(), label: file.clone(), kind: Kind::File, path: Some(path.into()), ..Found::default() }];
        for (n, line) in text.lines().enumerate() {
            if let Some(name) = line.strip_prefix("# test ") {
                found.push(Found { id: format!("{file}::{name}"), parent: Some(file.clone()), label: name.into(), line: Some(n as u32), ..Found::default() });
            }
        }
        found
    }

    fn tests_plan(&mut self, _provider: &str, _run: u64, ask: Ask) -> Result<Plan, String> {
        let ids: Vec<String> = match ask {
            Ask::Run(found) => found.into_iter().filter(|f| f.kind != Kind::File).map(|f| f.id).collect(),
            Ask::Discover => vec!["--list".into()],
            Ask::RunAll => Vec::new(),
        };
        let step = Step { command: Command::new("fake-test-runner").args(ids), label: "tests".into(), covers: Vec::new(), needs: Vec::new() };
        Ok(Plan { steps: vec![step], list_after: false })
    }

    fn tests_read(&mut self, _provider: &str, _run: u64, _step: u32, lines: Vec<Line>) -> Vec<Report> {
        lines.iter().filter_map(|line| {
            let (word, rest) = line.text.split_once(' ')?;
            let (id, message) = rest.split_once(' ').map_or((rest, None), |(id, m)| (id, Some(m.to_string())));
            let outcome = match word { "PASS" => Outcome::Passed, "FAIL" => Outcome::Failed, _ => return None };
            Some(Report::Ended(Ended { id: id.into(), outcome, duration_ms: None, message, at: None, text: None }))
        }).collect()
    }

    fn tests_step_ended(&mut self, _provider: &str, _run: u64, _step: u32, _end: StepEnd) -> Vec<Report> {
        Vec::new() // a reader that held lines back gives them here
    }
}

export!(Pack);
```

A real reader keeps what it needs per `(run, step)` -- a line cut at 64
KiB to join to the next line of the same stream, a result held until its
text is whole -- made at the step's first `tests_read` and dropped at
its `tests_step_ended`.

Every extension built on the 1.6 crate exports the five, with defaults
(nothing found, "no tests here"); only its manifest makes it a provider.
One may keep `api = "1.5"`, and runs on Fenix 1.5, when its component
doesn't import `test-provider-set`: when **no code reachable from its
exports calls `tests::provider`**, even behind a condition that never
holds at run time. What's linked counts, not what runs: a call the
compiler can't prove unreachable is imported, and Fenix 1.5 refuses the
component. Fenix's own test (`fenix-wasm/tests/f15.rs`) checks exactly
this for 1.6 on 1.5.

## Who calls a service

Any installed extension can call another's services, and so can Fenix
(a forge, the reading view), agents (a service that's a tool, a
resource or a prompt) and programs on the control channel. A service
that acts as you -- posts, moves an issue, sends a request with your
token -- says who may call it (API 1.6):

```toml
[engine]
api = "1.6"                    # needed: Fenix 1.5 would run it open

[contributes]
services = ["fenix.jira.tracker.comment", "fenix.jira.tracker.issues"]

[contributes.service_callers]
"fenix.jira.tracker.comment" = ["fenix.agenda"]
"fenix.jira.tracker.issues" = ["fenix.agenda", "agents"]
```

Each key is one of its services; its value is extension ids, and
`fenix` (Fenix's own features), `agents` (its agent tools, resources
and prompts) and `control` (the control channel), at most 32. Fenix
refuses anyone else before the extension is started or called, with
"fenix.jira.tracker.comment: fenix.jira takes it only from fenix.agenda,
not from acme.other". A service it doesn't name is open to anyone. An
agent tool, resource or prompt on a service that doesn't list `agents`
is refused when the manifest is read.

For a finer rule -- reads from anyone, writes from the agenda; ask you
once for anyone else -- `called_by()` says who called the service
`serve` is answering:

```rust
use fenix_extension_api::{called_by, called_by_extension, ServiceCaller};

fn serve(&mut self, call: u64, name: &str, payload: &str) -> Option<Result<String, String>> {
    // Allow what you name; refuse everything else, `None` included.
    let allowed = match name {
        "jira.comment" => called_by_extension("fenix.agenda"),
        "jira.issue" => called_by_extension("fenix.agenda") || called_by() == Some(ServiceCaller::AgentResource),
        _ => false,
    };
    if !allowed {
        return Some(Err(format!("{name} isn't open to that caller")));
    }
    // ...
}
```

Fenix sets it for each call: another extension by its id (Fenix knows
which asked, since each runs on its own), `Fenix`, `AgentTool`,
`AgentResource`, `AgentPrompt`, `Control`, or `Other(word)` -- an origin
a later API names (a remote session, a scheduled task), which a service
treats as untrusted: never as one of the others. A gate never lets
`Other` through. A service called by a
service sees that one, not the first in the chain. It's `None` outside
`serve` -- in `handle`, a command, after an `.await` -- so a service
that answers later reads it in `serve` and keeps it with the call. It
needs `api = "1.6"`; an extension that never calls it keeps loading on
1.5.

What each origin means:

- **An extension id** is that extension: Fenix knows which asked. It
  isn't proof of who published it: a package installed from a file is
  whatever its manifest says, and replaces the one of that id.
- **`fenix`** is Fenix's own feature, which an extension or a file you
  opened can set off: opening a binary file has the hex view asked, a
  link in a note `notebook.follow`, a Git command a forge.
- **`control` and the agents'** are programs running as you. No
  extension reaches Fenix's control channel through `permissions.ipc`,
  but one allowed to run a program (`permissions.process`) can run one
  that does: so in a gate they mean "a program of yours", never "no
  extension".

**If you list an extension, check what others can make it do.** A gate
that lets in `fenix.agenda` lets in whatever can make the agenda call
you: its own open services (`agenda.sync_quietly` sends what's queued),
a command run on its behalf (`run-command`), the control channel's
`fenix/agenda.clockIn`. Those are the agenda's to gate; until it does,
listing it means "the agenda, or anything that can move it".

## Forges

An extension can be a code-review forge (GitHub, GitLab) for Fenix's Git
pages. It names the hosts of the remotes it serves:

```toml
[[contributes.forges]]
name = "GitLab"
hosts = ["${setting:gitlab.base_url}", "*"]   # "*": any the others don't claim
```

For a repository whose `origin` is on one of them, Fenix calls its
`serve`. `forge::call(name, payload)` reads the call into a
`forge::Repository`: `root`, `remote`, `branch` and `number`. It may
read files under `root` and run its programs there.

| Service | When | Its answer |
|---|---|---|
| `forge.branch` | the Git status page is read | `forge::branch_answer(Some(&request))`: the branch's request for the page's header, or `None` |
| `forge.open` | `o` on the Git status page | it opens request `number`, or a new one for the branch |
| `forge.reviews` | the reviews are asked for | it opens them |

After it changes the repository (a request opened, a branch checked
out), `forge::refresh()` reads Fenix's Git pages again.

What you're doing comes as events too, for an extension that asks in
`contributes.events`: `saved` (`Event::Saved`), `diagnostics`
(`Event::Diagnostics`, the focused file's errors and warnings), `tasks`
(`Event::TaskEnded`), `typing` (`Event::Typing`, twice a second at most).

## Coding agents

Fenix talks to coding agents over the Agent Client Protocol (ACP): Claude
Code, Codex, Devin, Gemini CLI, and any other ACP server
([AGENTS.md](AGENTS.md)). An extension can bring one, ask one, and hear
what they do.

**Bringing an agent.** An agent is a program that speaks ACP on stdio.
The extension names it in its manifest, installs it in its tools folder
(or finds it), and says how it starts:

```toml
[[contributes.agents]]
id = "cline"                   # in acme.cline: its own name, or cline.*
name = "Cline"

[permissions]
process = ["/tools/*", "node"]

[activation]
on_startup = true              # so it's there when you open the agents
```

```rust
let found = find_program("cline", &["/tools/cline/bin"]);
agents::provide("cline", Some(&Command::new("node").args(["${tools}/cline/acp.js"])))?;
// agents::provide("cline", None) takes it away.
```

It's listed on the agents page (`SPC a p`) from when the extension is
installed, and offered once it has said how it starts; your own
`agents.servers` entry by the same id wins. Fenix runs it, as it runs its
own: permissions, edits, review and threads are the same for every agent.

**Asking an agent.** With `permissions.agents`, `agents::ask` sends a
prompt to an agent -- the project's default one (`agents.default`), or
one by id -- in a thread of its own, and gives back its answer when the
turn ends. It may read the project, not change it: whatever it asks
permission for is refused. The thread is on the threads page
(`SPC a t`), so you can see what was asked.

```rust
run::spawn(async {
    match agents::ask("Name this branch's change in five words.", None).await {
        Ok(answer) => notify(&answer.text),   // answer.stop_reason, answer.agent
        Err(e) => notify(&e),
    }
});
```

It's Fenix's service `agents.ask`: `{"prompt": "...", "agent": "codex"}`
in, `{"text", "json", "stopReason", "agent", "thread", "reverted"}` out.
An ask unanswered after 10 minutes, or by an agent that wants a login, is
an error. With no agent named, `agents.ask.agent` picks one, then
`agents.default`; `agents.ask.model` picks the model, when the agent
offers a choice -- a quick, cheap one for drafts.

**Asking with options (1.2).** `agents::ask_with` takes an `Ask`: what
to attach, the shape of the answer, a draft as it's written, whether the
thread stays, and how long it may take. It returns a handle at once:
await it for the `Answer`, or `cancel()` it.

```rust
let ask = Ask::new("Write this pull request's description.")
    .agent(None)                                         // agents.ask.agent, else agents.default
    .attach(Attach::diff(DiffOf::range("origin/main", "HEAD")))
    .attach(Attach::commits("origin/main..HEAD"))
    .attach(Attach::file(".github/pull_request_template.md"))
    .answer_as(schema)                                   // a JSON Schema: {title, body}
    .stream(true)                                        // agent_ask_progress, as it writes
    .show(Show::Thread)                                  // or Show::Hidden
    .timeout(Duration::from_secs(120));
let handle = agents::ask_with(ask)?;                     // handle.id(), handle.cancel()
let answer = handle.await?;                              // answer.json, answer.text, answer.thread
```

- **Attachments are read by Fenix**, so the extension needs no file or
  process permission to send them: `Attach::diff` (`DiffOf::Staged`,
  `DiffOf::Unstaged`, `DiffOf::range(base, head)`), `Attach::commits`
  (a range's messages), `Attach::file` (a file of the project, with your
  unsaved edits), `Attach::selection`, `Attach::diagnostics`, and
  `Attach::text` (anything it has). Each goes to the agent as a resource
  of its own, not pasted into the prompt.
- **Code asks you first.** The first ask that sends a diff, a file or the
  selection to an agent asks you, once for that extension and agent; the
  answer is kept. `agents.forget_ask_consent` makes every extension ask
  again.
- **A structured answer.** With `answer_as`, the agent is asked for one
  JSON block matching the schema (`type`, `properties`, `required`,
  `items`, `enum`, `additionalProperties`, `minLength`, `maxLength` are
  checked). Fenix finds it, checks it, and asks again once when it
  doesn't fit; `answer.json` is that value, or the ask is an error.
- **A draft as it's written.** With `stream(true)`,
  `Extension::agent_ask_progress(id, text)` is told the whole answer so
  far as it grows.
- **Read-only, for real.** The ask runs in the agent's most restrictive
  mode, when it offers one (Claude Code's *plan*); whatever it asks
  permission for is refused; and a file its turn changes anyway is put
  back at the end, from the thread's change ledger -- `answer.reverted`
  names them.
- **Hidden.** `Show::Hidden` (or `agents.ask.show = "hidden"`) deletes
  the thread once it's answered: it's never on `SPC a t`.
- **Cancel.** `handle.cancel()` cancels the turn and closes the thread;
  the ask ends with the error `cancelled`. It's Fenix's service
  `agents.cancel`, `{"call": <the ask's id>}`.

In the payload these are `attach` (a list of `{"kind": "diff", "of":
"staged" | "unstaged" | "range", "base", "head"}`, `{"kind": "commits",
"range"}`, `{"kind": "file", "path"}`, `{"kind": "selection"}`,
`{"kind": "diagnostics"}`, `{"kind": "text", "name", "text"}`),
`answerAs`, `stream`, `show` (`thread` or `hidden`) and `timeoutMs` (at
most 30 minutes).

**Hearing them.** With `contributes.events = ["agents"]`,
`Extension::agent_turn_ended` is told of each turn that ends, in any
thread: the agent, the thread, the project and the stop reason
(`end_turn`, `cancelled`, `max_tokens`, `max_turn_requests`, `refusal`,
`error`). With `permissions.agents` too, it's also told the thread's
title and what the agent said; without, those are empty.

### Tools for agents

A service can be a tool the coding agents call, through Fenix's MCP server:

```toml
[contributes]
services = ["counter.count"]

[[contributes.agent_tools]]
name = "count"
description = "How many there are, for the agent to decide whether to call it"
service = "counter.count"
input = '{"type":"object","properties":{"of":{"type":"string"}}}'
writes = false
```

Agents see it as `counter_count`: the last part of your id, then `name`. `serve` gets the arguments as JSON, and what it answers goes back. `writes = true` holds it back unless `agents.mcp.fenix_write` is on: say so for anything that changes something. An agent can be told anything your tool answers, so answer only what it should have.

It needs Fenix 1.1 or later: set `fenix = ">=1.1"` in `[engine]`.

**Classes, deadlines and toolsets (1.2).** A tool says what it may do,
and how long it may take:

```toml
[[contributes.agent_tools]]
name = "transition"
description = "Moves a Jira issue to another status"
service = "jira.transition"
class = "external"             # read, show, edit, run or external
timeout_ms = 120000            # the whole call; 30000 when it doesn't say, at most 600000
default = true                 # offered to agents without being asked for
```

| Class | What it may do |
|---|---|
| `read` | read what Fenix or the extension knows |
| `show` | move what's on your screen |
| `edit` | change buffers and files: needs `editor = "write"` or `filesystem = "project-write"` |
| `run` | start processes, run commands |
| `external` | act outside this machine -- post, send, change a remote system: needs `network` or `sockets` |

A tool with no class is `run` when it `writes`, else `read`. Agents' rules
are per class (and per toolset, and per tool). A tool's toolset is the
extension's: `jira` for `acme.jira`, the prefix of its tools' names; it's
offered by default only when a tool says `default = true`. A tool's
description is at most 300 characters and its input schema at most 2 KiB,
for an extension built for 1.2 (`api = "1.2"`): what every agent is given
on every turn has to stay short.

**The long tool.** `limits.call_ms` is how long the extension's *code*
may run before it returns; `timeout_ms` is how long the agent waits for
the answer. A tool that waits on something -- an HTTP request, a
program, a timer -- returns `None` from `serve` at once, and answers
later with `answer(call, ...)`, from a `spawn`, an HTTP reply or a
timer. Meanwhile its pages go on answering. It can say how far it's got,
and hear when it's given up on:

```rust
fn serve(&mut self, call: u64, name: &str, payload: &str) -> Option<Result<String, String>> {
    let payload = payload.to_string();
    run::spawn(async move {
        fenix_extension_api::progress(call, "asking Jira", Some(0.1));   // what the agent's card shows
        let answer = run::fetch(HttpRequest::post("https://jira.example.com/...", &payload)).await;
        fenix_extension_api::answer(call, answer.map(|r| r.text()));
    });
    None
}

fn service_cancelled(&mut self, call: u64) {
    // the agent cancelled, or timeout_ms passed: stop what's under way
    // for `call`; an answer given now goes nowhere.
}
```

Past `timeout_ms` the agent is told the tool took too long, and the
extension is told (`service_cancelled`). An extension that stops answers
every call it had with "the extension stopped: <why>". An extension
built before 1.2 has no `service_cancelled`; its late answer is dropped.

**Resources and prompts (1.2).** An extension can offer agents things to
read, and prompts their clients can offer you, each answered by one of
its services:

```toml
[[contributes.agent_resources]]
uri_template = "fenix://ext/jira/issue/{key}"   # each {name} lower case, digits and _
name = "Jira issue"
description = "An issue, with its comments"
service = "jira.issue"          # given {"uri": ..., "params": {"key": ...}}
mime_type = "text/markdown"

[[contributes.agent_prompts]]
name = "triage"
description = "Triage an issue"
service = "jira.triage"         # given the arguments; answers the prompt's messages

[[contributes.agent_prompts.arguments]]
name = "key"
description = "The issue's key"
required = true
```

They follow `agent_tools`' toolset and rules.

## Keymap flavours

A flavour -- another IDE's shortcuts, say -- is an extension of data
alone: a manifest and a keymap, no code.

```text
jetbrains-keys/
  extension.toml
  keymaps/jetbrains.toml
  README.md
```

```toml
[extension]
id = "acme.jetbrains-keys"
name = "JetBrains keys"
version = "1.0.0"
description = "JetBrains' shortcuts for standard keys"
categories = ["keymaps"]
runtime = "none"

[engine]
fenix = ">=1.5, <2"            # [[keys]] in an extension's keymaps
```

Its keymap is `[[keys]]` entries, as above. Fenix lays the chords in
order -- its own, then each extension's, then your `keybindings.toml` --
and the last that fits wins, so a flavour's go over Fenix's and yours
go over the flavour's:

```toml
[[keys]]
keys = "S-F6"
command = "code.lsp_rename"
scheme = "standard"            # Vim keys are left as they are
when = "text"                  # in a file's text; elsewhere, Fenix's

[[keys]]
keys = "C-w"                   # a key it has no command for: Fenix's
unbind = true                  # taken away rather than left to surprise
scheme = "standard"
```

- **`scheme = "standard"`** keeps it to standard keys. A flavour for Vim
  keys can say `vim`, and one for both `any`.
- **What it doesn't list stays Fenix's**: its standard keys are VS
  Code's, so a flavour only names what differs.
- **F-keys too.** The debugger's F5, F6, F9, F10 and F11 are Fenix's in
  every mode, but one a flavour binds goes to the flavour (from the
  Fenix after 1.5.2): JetBrains' `F9` resumes. Fenix's own keymap binds
  none of them, so without a flavour nothing changes.
- **What it can't take**: `Ctrl+K` (the leader), `Ctrl+Shift+P`,
  `Ctrl+\` and `Alt+X`, and nothing reaches past a terminal. A command
  Fenix doesn't have, or a key it can't read, is reported -- `SPC h K`
  says what's wrong, as it does for your own file -- and not bound.
- **Switching it off** (`SPC h x`) brings Fenix's keys back; `SPC h ?`
  lists the chords in use with whose each is (`from jetbrains`, the
  keymap file's name).

fenix-extensions' `cargo xtask validate` holds a keymap to the same
rules before it's packed. The store's
[JetBrains keys](https://github.com/tpedneault/fenix-extensions/tree/main/extensions/jetbrains-keys)
is the worked example: the IntelliJ platform's default shortcuts for
every command Fenix has, and a README saying what's different.

## Its manifest

```toml
[extension]
id = "acme.counter"            # publisher.name
name = "Counter"
version = "0.1.0"
description = "Counts"
runtime = "wasm"

[engine]
fenix = ">=1.0, <2"
api = "1.2"                    # fenix-extension-api's API

[activation]                   # nothing loads until one of these
on_startup = false
commands = ["counter.*"]
languages = ["markdown"]       # a file of one of these opened, or at the
                               # project's top or in src/ (Fenix 1.1)
markers = ["counter.toml"]     # a project holding one of these (Fenix 1.1)

[permissions]                  # nothing, unless it says
process = ["git", "${setting:counter.git}", "/data/tools/*", "/tools/*"]
                               # programs: by name; the path a setting
                               # holds; under its own folder; under its
                               # tools folder
network = ["api.example.com", "*.example.org", "${setting:counter.url}"]
                               # or ["*"], any host
secrets = ["counter.token", "counter.secret.*"]
                               # read, and kept (set_secret): by
                               # key, or by pattern
filesystem = "project-read"    # none, project-read or project-write
draw = "over"                  # draw over the editor (layers)
editor = "read"                # where you are, when its commands run;
                               # "write" to change what you edit too
sound = true                   # play WAVs of its own (play_sound)
fonts = true                   # the system's fonts, at /fonts/<n>
clipboard = true               # read the clipboard's text
sockets = ["*:5900-5999", "${setting:counter.hosts}", "udp://:5000"]
                               # see Sockets
ipc = ["discord-ipc-*"]        # local sockets, by name
listen = ["127.0.0.1:0"]       # ports to listen on, the loopback's
env = ["HOME", "JAVA_*", "${setting:counter.env}"]
                               # Fenix's environment variables it may
                               # read (env_var)
agents = true                  # ask your coding agents (agents.ask) and
                               # hear their turns end
folders = { notes = "${setting:notes.folder}|data:notes" }
                               # a folder of yours, at /folders/notes:
                               # a setting's path, else one in Fenix's
                               # data folder; made if it isn't there,
                               # and the setting reads as its full path.
                               # A map setting (name = folder) is a
                               # folder each, /folders/notes/<name>, the
                               # project's own value first, relative
                               # to the project; those aren't made
settings = ["ccsds"]           # read another's settings (ccsds.*), by
                               # the name before their dot

[[contributes.commands]]
id = "counter.open"            # its own name first
title = "Counter: open"

[[contributes.settings]]
key = "counter.url"
kind = "text"                  # text, bool, int, minutes, path, list, map,
                               # choice or secret (a map has columns =
                               # ["Key", "Name"])
description = "Where it counts"
default = "https://api.example.com"
project = true                 # a project may set it too (.fenix/settings.toml)
section = "Counter"            # its section of the settings page (SPC ,);
                               # the extension's name when left out
restart = false                # true: read only as it starts (a debug
                               # adapter it sets up then); changing it starts
                               # the extension again, in the running editor,
                               # instead of telling it (Event::SettingChanged)

[contributes]
services = ["counter.count"]
namespaces = []                # other names its commands, settings and
                               # services may start with (diagram): one
                               # word each, never fenix

events = ["saved", "typing"]   # what you're doing it's told of:
                               # saved, diagnostics, tasks (and
                               # task_started), typing, active, changed (a
                               # file's buffer, with editor = "read"),
                               # focus, view, debug, agents
                               # (agent_turn_ended; what the agent said
                               # only with permissions.agents)

[contributes.service_callers]  # who may call a service (api 1.6); one
"counter.count" = ["fenix.agenda", "agents"]   # not named: anyone

[limits]
call_ms = 30000                # how long a command or an event may take,
                               # up to a minute; 5000 when it doesn't say

[[contributes.contexts]]      # where its SPC m menu applies
name = "sketch"
markers = ["sketch.yaml", "{folder}.ino"]   # a folder holding one
languages = []                 # or a file in one of these (mermaid)
pages = []                     # or one of its own pages of these kinds
                               # (the PDF reader's surfaces, "pdf")

[[contributes.language_servers]]
name = "counter"
languages = ["markdown"]       # Fenix's names for them

[[contributes.agents]]          # coding agents it brings
id = "counter"                 # its own name, or one starting counter.
name = "Counter Agent"
login = "counter login"        # how to log in, for the agents page

[[contributes.test_providers]]  # test providers it is (API 1.6)
id = "counter"                 # its own name, or one starting counter.
name = "counter test"          # what the tests page calls it
languages = ["markdown"]       # files it scans when they're open
markers = ["counter.toml"]     # projects it serves
scan = ["tests/*.md"]          # files it scans when they aren't

[[contributes.project_kinds]]   # project kinds it knows (Fenix 1.6, no API)
id = "counter"                 # what kind = "counter" and templates say
name = "Counter"               # the settings page, the doctor, the explorer
tag = "CNT"                    # 1 to 4 of A-Z 0-9 + # .
color = "number"               # a theme role; constant when left out
markers = ["counter.toml"]     # files at its top; {folder} is its name
main = ["src/main.md"]         # what it opens on, the first that exists
```

An extension that starts with Fenix (`on_startup = true`) and has a
context naming markers or languages -- a language pack -- waits for
them as `[activation]`'s `languages` and `markers` do: it loads when a
file of one of its languages is opened, or a project of its is, not
when Fenix starts. One whose contexts name only pages starts with Fenix.
Either way, a command, a page, a service or its language server starts
it when it's used. Fenix 1.0 starts a pack with Fenix, and loads one that
only names `languages` or `markers` when it's used.

A context's menu is its keymaps' `[[local.<name>]]` entries
(`keymaps/*.toml`), keys after `SPC m`:

```toml
[[local.sketch]]
keys = "b"
label = "build"
command = "counter.build"
```

Its keymaps may give its commands chords too (API 1.5): `[[keys]]`
entries, as `keybindings.toml` has them (see
[Your keys](KEYBINDINGS.md#your-keys-keybindingstoml)) -- one key with its
modifiers, for a key scheme (`vim`, `standard`, `any`) and a place
(`anywhere`, `text`, `typing`, `not_typing`, `page`). Yours go over
them. `Ctrl+K`, `Ctrl+Shift+P`, `Ctrl+\` and `Alt+X` are Fenix's own,
and only Fenix's chords and yours reach past a terminal:

```toml
[[keys]]
keys = "C-Enter"
command = "database.run"
scheme = "standard"
when = "text"
context = "sql"     # only in a buffer of its SPC m context
```

`context` names one of its contexts (`[[contributes.contexts]]`): the
chord is there only in the buffers that menu is for, so two extensions'
`Ctrl+Enter` each run their own.

With standard keys a page's own keys work as they do with Vim keys --
letters act where you can't type -- and the leader opens on `Ctrl+K`, so
its `[[leader]]` and `[[local.*]]` keys are reached the same way.

What it says about its project -- a language server, a debug adapter, a
formatter, doctor checks, tasks -- Fenix keeps and uses there: nothing
waits on the extension.

Fenix holds it to `[permissions]`, and shows them before anyone
installs it. A command, setting or service starts with its own name, or
one of its `namespaces`; a setting under a namespace is read with
`setting` as its own are (the PDF reader's `reader.zoom`).

A name is one extension's, or no one's. A namespace is one word
(lowercase letters, digits, `-`, `_`), and only a `fenix.*` extension
may use the word `fenix`, as a namespace or as its id's last part. Only
switched-on extensions that run code claim names -- a theme, a data pack
or one switched off takes none -- and among them:

- Fenix's own settings (`gitlab.token`), services, commands, agent tools,
  toolsets (`git`, `debug`...) and prompts are Fenix's.
- A word it borrows -- its id's last part, a namespace -- never reaches
  under another's full id and a dot.
- A name under its own full id (`fenix.jira.tracker.about`) beats any
  borrowed word; between two full ids, the shorter that lists it has it,
  so a longer id never takes one.
- Between equal claims -- two ids with the same last part, or a namespace
  -- the machine's has it over yours, else the store's own (`fenix.*`),
  when only one is; otherwise neither does.
- Its agent tools and resources go by its toolset (its last part, `-` as
  `_`), which is one extension's like any name, and a resource's URI
  template is under `fenix://ext/<toolset>/`, its first part a word.
- The services Fenix asks of a store extension by name, giving it a file
  or having it act -- `ccsds.hex`, `pdf.open`, `vnc.connect`,
  `diagrams.render`, `notebook.link`, `notebook.follow`,
  `notebook.capture`, `agenda.tasks`, `agenda.timer`, `agenda.clock_in`,
  `agenda.clock_out` -- are asked only of that one (`fenix.ccsds`...),
  whatever else lists them.

A name left out isn't served, run, shown or given to it, and a caller of
such a service is told why. **A setting is never taken from an extension
that runs:** one that can't have every setting it declares isn't run at
all, so it never reads a default in the place of your value. Fenix says
what was left out in a notification as it happens -- one that stays, for
an extension not run -- and in the extension's details on the Extensions
page, under "Names left out". So a name that must be yours, a setting
that's a safety switch above all (`fenix.jira.seam_writes`), goes under
your full id.

A file Fenix reads for it -- `read_file`, a picture, a sound, a sheet or
a model, a file it opens or edits -- is read once, as its path is checked:
Fenix asks the open file where it is, so a link it puts in the
file's place, or a folder's, after the check is refused rather than
followed out of its folders. A file it opens is opened from those bytes.

## Limits

A command has 5 seconds, a page or a key 1 second, and activating it
10 seconds. `limits.call_ms` gives its commands, events and
services longer, up to a minute: a database query. That's how long its
code may run before it returns. A service that answers later has as long
as its caller waits: an agent's tool call, its `timeout_ms` (30 seconds
unless it says, up to 10 minutes), an answer given later included.

An extension does one thing at a time, but pages go first: laying out a
page, its keys, a paste and a surface's input are taken before the tool
calls and events waiting, so a page waits behind at most the one call
under way. `page::refresh` only marks a page to be laid out again
at the next frame: calling it a thousand times between two frames costs
one layout. So an extension taking in a stream (a socket's messages, a
program's output) can refresh as it goes -- but each call should return
in a few milliseconds, handling what came and leaving the rest for the
next event or a timer, since a frame's layout waits for the call under
way. Work longer than a call belongs in a program it runs
(`spawn`), an HTTP request or a timer, whose answers come as events. Its
memory is capped at 128 MiB. Past any of those, endless recursion, or a
panic, the extension stops with the reason on its output page, its
callers are answered, and Fenix carries on. It starts again with Fenix.

An agent tool's description is at most 300 characters, its input schema
at most 2 KiB (for an extension built for 1.2).

The API follows semantic versioning. An extension built against 1.N runs
on a Fenix that offers 1.M, N no more than M: a minor version only adds,
and an extension that uses what one added says so (`api = "1.2"`).
Nothing is removed or changed within 1.x: what a minor version adds is a
new import, or a new export Fenix calls only when the extension has it,
never a new case of `Event`. This Fenix offers 1.6: 1.1 added
`git_state` and `last_task`; 1.2 added `service_progress`, the exports
`service_cancelled` and `agent_ask_progress`, `agents::ask_with`, tools'
classes, deadlines and toolsets, and agent resources and prompts; 1.3
added notifications (`notify_with`, `notify_dismiss`); 1.4 added
`compose_with_ask`; 1.5 added the key scheme (`key_scheme`, `key_for`,
the export `key_scheme_changed`) and keymaps' `[[keys]]` chords; 1.6
added test providers (`[[contributes.test_providers]]`,
`tests::provider`, and the exports `tests_scan`, `tests_plan`,
`tests_read`, `tests_step_ended` and `tests_launch`), and who called a
service (`called_by`, `[contributes.service_callers]`). An extension
rebuilt on the 1.6 crate that uses nothing 1.6 added -- no code
reachable from its exports calls `tests::provider` -- may keep `api =
"1.5"`: Fenix 1.5 never looks for the exports it gains (see [Test
providers](#test-providers)). That's tested for 1.6 on 1.5 only; a
later minor will say so when it's tested too. Its
definition is `crates/fenix-extension-api/wit/world.wit` (its package
stays `fenix:extension@1.0.0` across 1.x, so what an older extension
imports is still found).
