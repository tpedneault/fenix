# Changelog

All notable changes to Fenix are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Fenix
uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.7.0] - 2026-12-05

### Added

- The sidebar and the explorer pages watch the folders they show: a file
  made, removed or renamed by something else shows as it happens, not on
  the next disk poll (which stays, for shares).

- Agents: `SPC a w` gives this project's agents folders and files outside
  it -- sent as the session's other folders, readable and writable
  through Fenix, and `@`-mentionable.
- Agents: `SPC a I` sends a picture file with the prompt, offering your
  newest screenshot; `@` on a picture sends the picture; a picture
  dropped on the window goes with the prompt.
- Any page's text -- an agent's thread, the Git pages, Search, a task's
  output, the tests, an extension's page -- is selected by dragging over
  it; `y` or `Ctrl+C` copies it, `Esc` lets go.

- macOS, 11 or newer, on Apple silicon and Intel: a `.dmg` and an archive
  for each with every release and nightly, and the whole test suite in
  CI. Finder opens files and folders with Fenix; quitting from the menu,
  the Dock or a log-out asks about unsaved work; a launch from Finder has
  your login shell's `PATH`; deleting goes to the Trash; the drives list
  has what's mounted. The build isn't notarised yet.
- On a Mac, Command: with standard keys it does what Ctrl does, and with
  either scheme it saves, copies, pastes, undoes, finds, opens and closes
  (Command-C and Command-V in a terminal too). Ctrl-click is a right
  click. `keys.option_as_alt` says which Option keys are Alt (the left,
  unless you say); the others type your layout's characters.

- The Git page shows what's in a new file, a new folder, or a stash
  before you act on it: `Tab` on a new file shows its contents, on a
  new folder its files, and on a stash the files it holds -- then a
  file's diff -- untracked ones included.
- `i` on a new file on the Git page ignores it -- in `.gitignore`, every
  file of its kind (`*.log`), or just in this clone (`info/exclude`);
  `U` takes it back out.
- Spin off (`b s` on the Git page): the commits not pushed yet move to a
  new branch, and the one you were on goes back to its upstream -- for
  "I committed on main". One step in the operation log, so `U` puts it
  back.
- Bisect: `B` on a commit (Git or Log page) starts one, good there and
  bad at HEAD; `r g` / `r b` / `r s` on the Git page mark each commit
  git checks out, the page says how many steps are left and then names
  the first bad commit, and `r a` ends it.
- A Tags section on the Git page, the newest first: `.` on a tag pushes
  it or deletes it, here or on the remote too; a tag deleted here comes
  back with `U`.

### Changed

- A new workspace (`SPC TAB n`) starts on a Home of its own, not on the
  buffer you were in -- that stays in the workspace you left.
- `SPC e G` opens the Git page of the repository the folder is in,
  without making it the project.
- The Git page catches up with an operation sooner: the files move
  between Unstaged and Staged as soon as `git status` has answered, and
  the rest of the page reads the repository with its `git` commands side
  by side instead of one after another (a refresh ran 16 in a row --
  well over a second on Windows). Operations in quick succession show
  each result as it lands, not only the last. The seven-pane panel
  (`[git] layout = panes`) reads its panes side by side too.
- Staging, committing and switching branch don't wait on `git` any
  more than they must, which shows most on Windows:
  - `s` and `S` on the Git page move the file between Unstaged and
    Staged as you press them; git's own answer replaces the guess once
    it's in.
  - An operation asked for while another runs is done next (the page
    says how many are waiting) instead of being refused, so `s` on file
    after file stages them all.
  - Staging a file starts 3 `git` processes instead of 8, and waits for
    just one: what the operation log records is read while it runs, and
    the repository's git folder is looked up once, not on every
    operation.
  - A commit runs in the background: hooks and signing no longer freeze
    the editor, and `Enter` again while it runs doesn't commit twice.
  - Switching branch (`SPC g w`, `b b` on the Git page) runs in the
    background too, with the new branch's name on the page and the
    modeline at once; the branch picker reads its four lists side by
    side.
  - An operation that finds the index locked for a moment by another
    `git` tries again instead of failing.

### Fixed

- An extension's page can keep Esc while it has something to clear: while
  one of its key hints names `Esc` (`.key("Esc", "clear")`), Esc goes to
  the page, as it does in Visual mode, rather than closing it. `q` still
  closes, and `:` stays the command line. Extensions built for 1.6 need
  nothing new. (#72)
- With more tabs than fit, a pane's tab strip says how many are hidden
  each side (`‹2 5›`), beside its split button, which no longer falls off
  the strip's end. (#50)
- The project doctor lists an extension's language server, debug adapter
  or formatter only where the project has files of its languages, or the
  extension knows the project by its markers: no Bash or JSON server in a
  Lua project with neither. (#52)
- Debugger: continuing or stepping lets go of the line it was stopped on
  at once -- its highlight, the stack, the values written inline -- until
  the next stop lights its own. Most debug adapters don't say they've
  resumed when Fenix asked them to, so the old line stayed lit as if it
  were still stopped there.
- A commit message, or a request's description, written by the agent is
  written in a thread of its own -- never the one you're talking in --
  deleted once it's written.
- The sidebar (`SPC e t`) and the explorer pages catch up with files and
  folders made, removed or renamed by something else -- a terminal, an
  agent, a save as, `git checkout` -- within a couple of seconds, keeping
  their open folders and selection.
- Opening a project whose last file was in a project nested in it (a
  crate of a Cargo workspace, a package of a monorepo) lands in the
  project you opened, not the nested one: in a project's workspace, its
  files are its own, whatever project markers sit between. The sidebar,
  search, tasks, Git and extensions follow.
- An extension follows you to another workspace's project from its Home
  or a page, not only from a file.
- Home's project rows, `SPC p P` and `project:` launchers open a project
  in its own workspace, as the hub does; a file of a project that has a
  workspace opens there; going back to a project's workspace leaves what
  it shows; a project whose folder is gone isn't opened (or restored) as
  an empty workspace; two projects of one folder name get workspaces told
  apart (`back/app`).
- Git actions, the Git panel and the history act on the project you're
  in, not on one whose panel was left open in another workspace.
- `SPC a a` in another project brings that project's last thread; new
  threads and the thread list are the project's, never the folder Fenix
  was started from.
- The terminal panel is each project's own shell; another project's runs
  on until you're back.
- An extension started again in another project gets that project's
  settings; a file of no project doesn't keep it in the old one.
- A new workspace's Home is in no project, not the last one you were in.
- In a project with nested ones (a Cargo workspace, a monorepo): a nested
  project's own `.fenix/settings.toml` and `.fenix/tools.json` apply to
  its files (and `SPC p y` asks about them); `SPC p t` offers its tasks,
  then the project's; extensions' language servers, formatters and
  launches apply to its files; extensions are told the project they run
  in; it has one tests page with its providers.
- One project reached through a link, or spelled in another case on
  Windows, is one project in the list and one workspace.
- Remote projects aren't shown as missing in the hub, and open on their
  last file.
- `fenix <dir>` with a session of several windows keeps the focus where
  the project opened.

- A forge extension asked to act on a repository other than its project's
  (`o` on a Git page) starts again in that repository first: your agent
  writing a merge request's description read the branch's diff and
  commits from the project the extension had started in, and couldn't
  find the branch.

- A remote's `HEAD` was listed as a branch with some versions of Git.

## [1.6.0] - 2026-11-15

### Added

- A nightly build: `master`, built each night it changed, on one rolling
  pre-release tagged `nightly` (never "latest", so release links don't
  move), versioned `1.6.0-nightly.YYYYMMDD` -- the Windows installer and
  zip, the Linux archive, `.deb` and `.rpm`, under names that are the
  same every night. It installs over a release, and the next release
  over it. Nothing is built on a night `master` didn't change.
- `updates.channel`, `stable` by default: `nightly` has Home say when a
  newer nightly is out, as well as a newer release. On `stable`,
  nightlies are never mentioned.
- A nightly build says which it is: `fenix --version`, the window title
  and Home give its version, and `--version` and Home the commit it was
  built from.
- Vim: the motions `ge` `gE` `g_` `|` `+` `-` `_` `Enter` `(` `)` and `H`
  `M` `L`; searches (`d/foo<CR>`, `dn`, `d*`) and marks (`d'a`, `` y`a ``)
  as an operator's target, and Visual's; ``` `` ``` and `''` back to
  where the last jump left (#22).
- Vim: `R` (Replace mode, Backspace putting back what was there), the
  `gU` `gu` `g~` `g?` operators, `gq` and `gw` (wrap at `:set tw=N`, 79
  without), `>` and `<` with any motion, `!{motion}` and `:{range}!` to
  filter lines through a command, `gJ`, `gi`, `gI`, `U`, Visual `Ctrl-A`
  and `g Ctrl-A`, and counts on `.` (`2.`), `i`, `a`, `o` and `R` (#23).
- Vim: Insert's `Ctrl-W`, `Ctrl-U`, `Ctrl-H`, `Ctrl-R {register}`,
  `Ctrl-T` and `Ctrl-D`; pickers' queries (find file and the rest) take
  `Ctrl-W` and `Ctrl-U`, and a page's fields `Ctrl-U` (#25).
- `edit.wrap_lines`, `edit.upper_case`, `edit.lower_case` and
  `edit.join_lines`, for either key scheme, in the palette.
- [Differences from Vim](docs/VIM_DIFFERENCES.md), and a suite of cases
  checked against real Vim (`dev/vim-conformance/check.py`) that `cargo
  test` holds Fenix to.
- Extension API 1.6, for extension authors: test providers. A language
  pack names its runners in `[[contributes.test_providers]]` (with
  `engine.api = "1.6"`) and answers five new exports -- `tests_scan`,
  `tests_plan`, `tests_read`, `tests_step_ended`, `tests_launch` -- with
  the tests in a file, the commands to run, what it read in their
  output, and how to debug one; `tests::provider` says which runner it
  found. The test explorer that calls them is in this
  release, off until you turn it on (`tests.enabled`). An extension
  rebuilt on the 1.6 crate may keep `api = "1.5"`, and still runs on
  Fenix 1.5, when no code reachable from its exports calls
  `tests::provider`. See
  [Writing extensions](docs/WRITING_EXTENSIONS.md#test-providers).
- Extension API 1.6: a service knows who called it. `called_by()` (the
  import `called-by`) says, while `serve` runs, which extension asked, by
  its id -- or Fenix itself, an agent's tool, resource or prompt, the
  control channel, or `Other` for an origin a later API names;
  `called_by_extension(id)` is the safe check, true for that extension
  alone. `[contributes.service_callers]` names who may call a
  service, and Fenix refuses anyone else before the extension runs; a
  service it doesn't name is open to anyone, as before. Both need
  `api = "1.6"`. See
  [Writing extensions](docs/WRITING_EXTENSIONS.md#who-calls-a-service).
- Language packs declare the kinds of project they know, in
  `[[contributes.project_kinds]]`: an id, a name, a one-to-four-letter
  tag, a theme colour, the files that mark one and the file it opens on.
  With the Java pack installed a Maven project is `JAVA` in the hub, on
  Home, in the modeline, the doctor and the settings page, as a Rust one
  is `RS`; installed, updated, switched off or removed, the tags follow
  without a restart. A pack's kind names only a project Fenix would call
  a plain `DIR`: one Fenix recognises itself (a Rails app with a
  `package.json` is JavaScript) keeps its kind with any pack installed,
  and declares `kind = "ruby"` if it wants the pack's. A pack may add
  markers to one of Fenix's own kinds (`deno.json` to JavaScript), for
  folders Fenix's own markers don't name. No pack may claim one of
  Fenix's markers, tags or kind names, and none of a pack's markers makes
  your home folder, a folder above it or a drive's root a project --
  nor, now, does a pack's context marker.
  Detection only looks at which files exist -- no extension code runs,
  no file is read -- and a project on another machine is never looked
  at. The section needs no extension API: Fenix 1.5 ignores it. An
  extension is told its project's kind as `("kind", id)` in `here()`'s
  project `meta`. See
  [Writing extensions](docs/WRITING_EXTENSIONS.md#project-kinds).
- `tests.enabled`, off, on the settings page under Completion & LSP,
  with `tests.list_automatically`, `tests.on_save`, `tests.problems`,
  `tests.inline`, `tests.gutter`, `tests.timeout_minutes` and
  `tests.keep_results`: the test explorer, off by default in this release
  while it gets its first use. Turned on, Fenix
  scans, lists and runs tests through the providers of extensions that
  have them, their output in *Test output* (`tests.output`), from its
  page (`SPC T T`), `SPC T` and the file: a mark in the gutter beside
  each test, a click running it, a failure's message after its line and
  as a problem, *Run test*, *Debug test* and *Show in Tests* on the right
  click. `SPC T d` (`d` on the page) debugs a test: its provider's launch
  starts at once, after a build when it asks for one (its output in *Test
  output*); it isn't remembered as the project's last launch. In a file
  a provider serves, `SPC p r`, `SPC p T`, Fenix's own lens ("▶ Run test
  | Debug") and rust-analyzer's run and debug lenses on a test go
  through the explorer, as does agents' `run_test`; elsewhere they're as
  before. A test run is `last_task`, extensions asking for `tasks` hear
  `task-started` and `task-ended`, and it notifies once as
  `notifications.tasks` says. Agents get `tests`, `test_failures`,
  `run_tests` and `debug_test`; the control channel `fenix/tests`,
  `fenix/tests.failures` and `fenix/tests.run`. Off, nothing of
  it is offered -- not on the leader, the keys' page, `SPC h k`, the
  palette nor `fenix/commands` -- and keys of yours under `SPC T` stay
  yours.

- A file whose built-in language server isn't installed (rust-analyzer,
  pyright, clangd, gopls, ...) brings a notice with the command that
  installs it; `SPC l i` (or the notice's action) shows the command and
  runs it in Task Output on `y`, then starts the server. Nothing is
  installed without that `y`; where no safe install exists (clangd on
  Linux), the notice links to how. The doctor and Tool Status offer the
  same commands, Go and Lua included (#43). `lsp.offer_install` (on)
  turns the notice off.
- `.editorconfig` is read: `indent_style` (tabs included), `indent_size`,
  `tab_width`, and on save `end_of_line`, `charset`,
  `trim_trailing_whitespace` and `insert_final_newline`, with `root =
  true` and glob sections. It comes after a project's
  `.fenix/settings.toml` and before your `settings.toml`. `SPC f c` shows
  what applies to the file.
- Inlay hints, on by default: where a file's language server offers
  them, a variable's type after its name and a parameter's name before
  an argument, dimmed in the line. Asked for the lines in view, after
  typing pauses and when the server refreshes them; they move with your
  typing until then, and soft wrap, extra carets and selections go by
  where they're drawn. `lsp.inlay_hints` (on), `lsp.inlay_hints_off`
  per language, and `SPC t i` to turn them off and on.
- `restart = true` on an extension's setting (`[[contributes.settings]]`):
  one it reads only as it starts. Changing it starts that extension again,
  in the running editor, and the settings page says so, rather than the
  new value waiting for Fenix to restart. (#40)
- `fenix/state` reports `stats`: frames drawn and wake-ups since Fenix
  started, to check that an idle Fenix stays idle. (#74)

- Remote projects (preview): a terminal opened in one is a shell on its
  machine, Git is that machine's `git` (the status page, staging,
  commits, diffs, the gutter, the log, branches, rebases, the explorer's
  badges), and the Search page searches there with Fenix's own engine,
  no `rg` needed; a replace writes the files there. By the same keys as
  a local project's.
- Bring your settings over from another editor (`SPC h i`, or `i` on the
  welcome's first step): VS Code's `settings.json` and
  `keybindings.json` (stable, Insiders, VSCodium, Code - OSS, Cursor and
  Windsurf, on Windows and Linux), a Neovim `init.lua` or `init.vim`, or
  a `.vimrc`, read into the settings and `[[keys]]` Fenix would write --
  font, theme, indent, wrap, line numbers, format on save, the key scheme
  and more -- shown first with what couldn't be brought over and why.
  Nothing is written until `y`; your own settings and keys stay unless
  `R` replaces them. Vim and Neovim configs are read, never run.
- `editor.line_numbers`: absolute, relative or off when Fenix starts
  (`SPC t n` still cycles them).
- [Coming from another editor](docs/COMING_FROM.md): Fenix for Neovim,
  Helix and VS Code users.
- Keymap flavours as extensions of data: an F-key a `[[keys]]` entry
  binds -- yours, or an extension's -- goes to it rather than the
  debugger's F5, F9, F10 and F11, so a flavour can rebind them; the keys
  page (`SPC h ?`) says whose each chord is. Writing extensions has a
  section on them, and the store's JetBrains keys is the first.

- Screen readers, a first step: Fenix tells Narrator, NVDA, JAWS, Orca
  or VoiceOver the text you're in with its cursor and selection, an
  open prompt, the modeline, and each change of mode and message,
  through AccessKit. Nothing is worked out until a screen reader asks;
  `accessibility.screen_reader` turns it off. Pickers, which-key, the
  terminal and the other panes are the next steps
  (docs/plans/screen-reader.md).

### Changed

- A folder of SCOS-2000 MIB tables (`vdf.dat`, `ccf.dat`, `pcf.dat`, ...)
  is no longer a project of its own. A MIB folder in a repository is
  part of the repository's project: its files are that project's, and
  `SPC p` (tasks, the doctor, finding in the project, the explorer,
  settings) acts on the repository. It isn't listed under the
  repository in the project hub any more. If you had added it to your
  projects and have the repository there too, it's taken off the list
  once, when Fenix first starts, and a notification names each folder
  and the project it's in now (`SPC p a` adds one back). Any other --
  one with something of its own (a `.fenix/` folder, a `setup.py`, ...),
  one whose repository isn't among your projects, one with nothing
  around it but your home folder -- stays on your list and opens as the
  folder you chose. A MIB folder with nothing around it is in no
  project, as any other folder is. Nothing in the
  folders changes, and a MIB made with the SCOS-2000 MIB template is
  still its own project. MIB is no longer a kind of project: one that
  says `kind = "mib"` is shown as a plain project (`DIR`). Until the MIB
  extension finds MIB folders inside a project by itself, list yours in
  the project's `mib.roots` (`SPC k ,`).
- A project's declared kind that Fenix doesn't know (`kind = "java"` in
  `.fenix/settings.toml` without the Java pack) is still ignored for
  what the project is, but never lost: the settings page shows it, and
  moving through the kinds with `h` and `l` no longer writes the first
  of Fenix's kinds over it -- nothing is written until Enter picks a
  kind, and `r` on the row removes it. Once a pack declaring it is installed, it counts. A template may
  name any kind id; a project made from one naming a kind that isn't
  Fenix's declares it. Only a template whose kind isn't an id (`a-z`
  first, then `a-z 0-9 - _`, at most 24) is refused.
- The new-project wizard lists "Start from" last, after the groups of
  extensions' templates. Home leaves five cells for a project's kind, so
  a four-letter tag (`MONO`) no longer touches its name.
- Release candidates are dropped from the release process in favour of
  the nightly ([how releases work](docs/RELEASING.md)), and the
  unreleased `updates.prereleases` setting with them, replaced by
  `updates.channel`.

### Fixed

- A name is one extension's or no one's. A service went to the first
  extension listing it, by id, so an impostor could take the calls meant
  for another. Now only switched-on code extensions claim names; a
  borrowed word (an id's last part, a namespace, which is one word) never
  reaches under another's full id; a full id beats a borrowed word, the
  shorter of two; only `fenix.*` extensions may use the word `fenix`;
  and a service, command, setting, agent tool, toolset, prompt or
  resource template two claim equally goes to the machine's, else the
  store's own, else no one. An extension that can't have a setting it
  declares isn't run, so it never reads a default in the place of your
  value. What's left out is said in a notification and in the
  extension's details on the Extensions page, and a caller is told why.
  Every extension in the store keeps all its names.
- An extension could declare one of Fenix's own settings as its own --
  `gitlab.token`, say -- and be given its value without asking for the
  secret, and read another extension's settings by the word its id ends
  in; neither now.
- The services Fenix asks of a store extension and gives a file or an
  action with (`ccsds.hex` every binary file you open, `pdf.open`,
  `vnc.connect`, the reading view's, the control channel's agenda and
  notebook calls) are asked only of that extension; a forge's host two
  claim equally goes as a name does, rather than to the last by id, which
  was given the repository; an agent resource's template is under its
  own `fenix://ext/<toolset>/`, so it can't take reads meant for
  another's; and an extension named like one of Fenix's toolsets (`git`)
  no longer has its tools under that toolset's rules.
- No extension reaches Fenix's own control channel through
  `permissions.ipc` (`*`, `fenix-*`, a path, a link).
- An extension changing a setting of its own that names a folder of its
  (the MIB extension's `mib.roots`) gets that folder right away: it
  starts again once what it changed it in is done, as when you change it
  on the settings page, rather than when Fenix next starts. A
  notification says so each time ("Hello now reads /srv/mibs/OPS
  (mib.roots)", with the setting a key away), the folder isn't made if
  it isn't there, and the extensions that read the setting read it anew.
  Neither it nor one sharing the folder starts again more than three
  times a minute for it. An extension's folder permission now reads
  "Read and change the folders your X setting names -- it may change
  that setting itself, if it's one of its own".
- Opening a project from before 1.5 no longer deletes its
  `.fenix/project.ini` when there's nothing in it to move (empty, or
  comments alone), which left a folder that file alone marked no longer a
  project; sections and keys Fenix doesn't move (and comments) stay in
  it, where they were deleted with the moved ones.
- With Git blame shown beside a file (`SPC g B`), a problem on a line
  colours that line's number, as without blame; it coloured the blame's
  text before it.
- Extensions install and run on a pre-release build of Fenix, which
  counts as the release it leads to for an extension's `engine.fenix`
  range.
- Vim: `dj`, `dk`, `cj`, `yk` and the like take whole lines, as in Vim
  (they took the text between the two cursor positions); `dd` lands on
  the first non-blank; deleting the last lines takes the line break
  before them; `yy` leaves the cursor where it was; linewise `p` after a
  last line with no line break; `{count}r` and `5x` leave the cursor where
  Vim does; `J` adds no space before a `)` or after a blank.

- An idle window draws nothing and hardly wakes: the disk check and the
  modeline's Git status, every two seconds, no longer redraw the window
  when they find nothing new, nor does the Git page's status rewrite
  itself; and the clock that times extensions' calls sleeps while none
  runs, rather than waking 100 times a second. With 40 extensions on
  Linux, 20 s idle went from 20 frames and 170 thread wake-ups a second
  to none and 3. (#74)
- The extensions that start with Fenix load once its window has drawn
  its first frame, rather than alongside it: with 40, the first frame
  came about 200 ms sooner, as soon as with none. (#33)
- An extension installed from a terminal (`fenix --install-extension`)
  is put in use by the Fenix that's running within a few seconds, as one
  installed from the Extensions page is, rather than at the next start;
  the command says so. (#40)

- With standard keys, `Alt+F5` and `Alt+Shift+F5` go to the next and
  previous changed hunk, as the keys table says, rather than starting
  or stopping the debugger.

- Text sent as Unicode characters rather than key presses (Windows'
  `SendInput` with `KEYEVENTF_UNICODE`: dictation, the on-screen
  keyboard, password managers' auto-type, automation tools) is typed
  into buffers, prompts, pickers and terminals, as is text an input
  method commits (#37).
- Right-to-left text (Hebrew, Arabic) is shown in place: a line that
  starts with it is no longer pushed off the pane's right edge with its
  line number, and the caret, the selection, search matches and clicks
  land on its characters as they're drawn (#17).

## [1.5.2] - 2026-11-11

### Added

- Soft wrap, off by default except in Markdown, `.txt` and `.text` files:
  long lines go on under themselves at the pane's width, by buffer
  (`SPC t w`, `Alt+Z` with standard keys), with `editor.wrap` and
  per-language lists; an agent's prompt wraps. `gj` / `gk`, and with
  standard keys and in Insert the arrows, `Home` / `End` and `PageUp` /
  `PageDown`, go by screen rows (#107).
- Semantic highlighting, on by default: where a file's language server
  offers semantic tokens, they're laid over the grammar's colours
  (parameters, macros, interfaces and constants told apart, mutable
  names underlined). They follow your typing until the next answer, and
  a large file is asked only for the lines in view.
  `lsp.semantic_highlighting` (on) and `lsp.semantic_highlighting_off`
  turn it off globally and per language. Themes gain optional
  `syntax.interface`, `syntax.parameter` and `syntax.macro` keys (#105).
- Code lens, off by default (`lsp.code_lens`): what a language
  server offers for a function or test ("▶ Run", "3 references") on a
  dimmed row of its own above it, run with a click or `SPC c l`. Fenix
  adds its own "▶ Run test" over tests the server offers no run for
  (`lsp.code_lens_tests`). While a file has lenses, its pane goes by
  rows: it snaps rather than eases, and sticky scroll is off, which is
  why it starts off (#106).

### Fixed

- A file that changed on disk between being closed and opened again is
  sent to its language server again, so the server no longer works from
  the text it had before.

## [1.5.1] - 2026-11-11

### Added

- `SPC a g` (`agents.pipeline_go`; `Ctrl+K a g` with standard keys) picks
  up a pipeline run that stopped: on any of its steps, or `Alt+G` on its
  run in `SPC a t`, the gate of the step it stopped at comes back as it
  was. At a gate it goes on, as `y`. This holds across a restart: a run is
  kept beside its threads (`runs/<run id>.json` in the agents' state
  folder), written as it moves, so one Fenix was closed on comes back
  stopped at the step it was on. It's kept until it's done, archived or
  deleted; an older Fenix ignores it and reads the threads as before.
- `r` at a pipeline's gate runs the step again, on a thread of its own,
  with the prompt it had.

### Changed

- A pipeline step that ends badly asks at its gate rather than ending the
  run, saying why: a command you refused (the agent's turn ends
  `cancelled`), `SPC a k`, a token or request limit, a refusal, an agent
  that stopped and was started again, a review with no findings list, a
  command that still fails with its rounds used up. `y` goes on with what
  the step got to (its plan, else its last answer; for a command, "go on
  anyway"), `e` edits it first, `r` runs the step again, `n` stops; with
  nothing to pass on, only `r` and `n`. So `SPC a k` on a step stops the
  step and brings up its gate, where `n` stops the run: it stopped both at
  once before.
- A run that stops (`n` at a gate, `q` in the pane `e` opened, an agent
  that can't take the prompt) is kept rather than dropped, and its notice
  says how to go on: *stopped at plan's gate -- SPC a g picks it up*.
- The built-in plan steps ask for the plan in the agent's answer, not
  written to a file.
- A question to run a command shows the command's own lines -- the first
  five and the last, with how many more between -- in at most eight rows,
  and `v` on it shows the whole command, then the input as the agent gave
  it. Another question's title takes up to three rows, and once answered
  its line keeps the answer whole and cuts the question.

### Fixed

- A permission card whose title had line breaks in it (a heredoc: `cat >
  plan.md <<'EOF'`) moved every row under it off its background: the
  highlight for `y` sat rows above *Yes*. A row of a page is one line now,
  whatever text it's given: a line break, a tab or another control
  character is a space. A tool card's title, an answer's name, a plan
  entry and a field's title are made one line on purpose.
- Wide characters (CJK, emoji) ran an agent's card, its answers and its
  Markdown past the dock's edge: `fit` and `wrap` counted characters, not
  cells. They count cells now, and a tint, a hairline or a card over wide
  text keeps to its width.
- In a short dock a question's answers could be below the view, the
  card's first row being the one kept in view: the chosen answer is.
- In a narrow dock, a queued prompt's note and the keys under an agent's
  question ran past the edge; the keys go on to a second row.
- A step's gate was taken back as soon as its thread's agent started,
  though no round had begun: shown again after a restart, a step lost its
  gate. Only a turn under way takes it back.

## [1.5.0] - 2026-11-10

### Security

- A project's own programs wait to be allowed. `.fenix/tools.json` (its
  language servers, debug adapters and tasks) and `.fenix/lsp/*.json` (a
  server's settings) are used only once you've said yes for that
  project, with `SPC p y` (`project.trust`), which shows the file and
  asks. Before, opening a file in a project started the language server
  the project named, so a repository you had only just cloned could run
  a program of its choosing. The answer is kept outside the project and
  asked again when those files change. Projects you already used keep
  working; what the wizard, the settings page and the doctor write for
  you needs no allowing.

### Added

- Remote projects, a preview: `SPC p R` (`project.open_remote`) opens a
  folder on another machine as a project, over SSH, with the system's
  `ssh` and a small helper Fenix copies there (Linux; no administrator
  rights). The explorer, the sidebar and the file picker list it; files
  open, edit and save there, and aren't written over when they changed
  there; a dropped connection is made again by itself. Terminals, Git,
  search, language servers, tasks and the debugger don't work on a
  remote project yet. See FEATURES.md's Files and projects.
- A welcome for a first run (`SPC h w` brings it back): what Fenix is,
  then a step each for how you'd like to edit (Vim keys, recommended, or
  standard keys), a theme and the text size, the extension packs, and
  where to learn -- the tutorial in the keys you picked, the keys page, a
  folder to open. Every choice is in use as it's made; a click on a
  choice picks it. The packs are on a view of their own
  (`extensions.welcome`).
- Standard keys: a traditional IDE's way to edit, beside Vim's
  (`editor.keys = "standard"`, `SPC t k`, or the welcome's question). A
  file's text is typed into at once; Shift with a movement selects, and
  typing replaces the selection; Ctrl+C/X/V/Z/Y/S/A, Ctrl+F and Ctrl+H on
  the Search page, Ctrl+P, Ctrl+Shift+P, F12, F2, Ctrl+/, Alt+↑/↓ and the
  rest of VS Code's keys on Windows and Linux; undo a word or a line at a
  time. The leader's menu, every extension's keys in it, opens on Ctrl+K
  (`keys.leader_chord`). Home, Git, diffs and listings are browsed with
  their own keys. Compose panes send on Ctrl+Enter; an agent's question is
  answered with a click, or Alt and its key. See KEYBINDINGS.md's Standard
  keys, and ADR 0004.
- More cursors, with standard keys: Alt+click adds one (or takes it away),
  Alt+Shift+drag makes a column; typing, deleting, Enter, Tab, the arrows
  and pasting happen at each, as one undo step, and undo and redo bring
  the cursors back (`editor.multi_cursor_modifier = "ctrl"` for Ctrl+click
  instead).
- More cursors from the keyboard, with standard keys: Ctrl+D selects the
  word under the cursor, then adds a cursor on the selection's next
  occurrence each time; Ctrl+Shift+L puts one on every occurrence;
  Ctrl+Alt+↑/↓ add one on the line above or below. A selected whole word
  finds whole words only. They're commands too
  (`edit.add_next_occurrence`, `edit.select_all_occurrences`,
  `edit.add_cursor_above`/`below`).
- Chords are keymap data: `[[keys]]` in `keybindings.toml` and in
  extensions' keymaps binds or unbinds a key with its modifiers (`C-s`,
  `C-S-p`, `F12`) for a key scheme and a place; Ctrl+S, Ctrl+Z and the
  rest can be rebound with Vim keys too. `SPC h b`, `SPC h k` and `SPC h K`
  cover chords, and the palette's `Tab` binds one.
- Commands for what only Vim keys, Ex or the right-click menu did:
  `code.hover`, `code.goto_definition`, `code.references`,
  `code.toggle_comment`, `edit.copy`/`cut`/`paste`/`select_all`, moving
  and copying lines, the `:sort` variants, `lsp.restart`,
  `nav.goto_line`, the bracket jumps (`nav.next_problem`…, on `SPC ]` and
  `SPC [` too), panes by number, a tab to the next pane, the recent-buffer
  switcher, and a keys page (`SPC h ?`).
- Extra cursors come back with the session (without their selections,
  as the main cursor's isn't kept) when the file's text is the one they
  were left in; a file changed since gets its main cursor back only.
- The thread list (`SPC a t`) groups a pipeline's run as one entry:
  what was asked, the pipeline, how it ended and when, its steps folded
  under it with their agent and state. `Enter` on a run shows its
  summary, `Alt+R` reviews its changes as one; `Alt+A` archives a thread
  or a whole run (it's never deleted; `Alt+H` shows archived ones), and
  `SPC a l` (`agents.threads_everywhere`, or `Alt+P` in the list) shows
  every project's threads by project; `SPC a z` (`agents.archive`)
  archives the thread the panel shows. A step's thread keeps which run
  and step it is; threads kept before are single entries.
- Auto-save, off unless chosen on the Settings page: `editor.auto_save =
  "after_delay"` saves a file a moment after its last edit
  (`editor.auto_save_delay_ms`, a second), `"on_focus_change"` when you
  leave it for another buffer, pane or application. It never writes over
  a file that changed on disk (it waits until you've settled that), nor
  a buffer with no file, a file not yet on disk, a read-only one or a
  remote project's, and it doesn't format.
- A newer Fenix, said on Home: with `updates.check` on (off unless you
  turn it on, as Fenix goes on the network only when asked), GitHub's
  latest release is looked for once a day; `app.check_for_updates` looks
  now. Nothing is downloaded or installed. `update_check = false` in a
  machine's `policy.toml` switches both off for everyone.
- More of VS Code's keys, with standard keys: Ctrl+Shift+K deletes the
  line, Ctrl+Enter and Ctrl+Shift+Enter open one below or above, Ctrl+L
  selects the line (again, the next), Ctrl+U takes back the last cursor
  move or added cursor, Ctrl+Shift+\ goes to the matching bracket,
  Ctrl+] and Ctrl+[ indent and dedent, Ctrl+Shift+[ and Ctrl+Shift+] fold
  and unfold, Ctrl+\ splits the pane, Ctrl+Shift+G opens Git. The F-keys
  were already the debugger's.
- Every problem in one list: `code.problems` (Ctrl+Shift+M, `SPC c p`),
  errors first, the quickfix list too; and the project's symbols as the
  language servers find them for what's typed: `code.project_symbols`
  (Ctrl+T, `SPC c j`).
- A split button after each pane's tabs.
- Extensions: the welcome offers a Python pack -- the Python language pack, Jupyter
  notebooks (`fenix.jupyter`, `.ipynb` files run on a kernel) and the CSV table.

### Changed

- Extra cursors stay through an edit made elsewhere -- a language
  server's, an agent's, a format, the file reloaded, an undo or redo --
  moving with the text, where they went back to one cursor. One in text
  that was replaced or deleted goes. A language server's edits, a
  format, a resolved conflict, a project replace and a reload replace
  only the lines that changed, so cursors, marks and an extension's
  decorations in the rest stay where they were.
- The overview ruler down a code pane's right edge marks extra cursors
  and information-level problems too, and a click on (or near) a mark
  goes to that line exactly. It's still on by default, as it has been
  since 1.0 (`appearance.overview_ruler`).
- Rainbow brackets (`appearance.rainbow_brackets`) go by the syntax
  tree: a bracket in a string or a comment isn't coloured, and a closing
  bracket is its partner's colour. The colours are the theme's: a theme
  file's `[brackets] colors`, or its function, keyword and type colours
  (they were the mode colours).
- `fenix/commands` reports the keys that run a command now: a chord
  (`C-s`) over the leader's keys, which standard keys write with their
  chord (`C-k g g`).
- Hints, messages and toasts say the keys of the scheme in use.
- The refactor preview (a rename, a code action) shows each change as its
  own hunk, files named from the project root; `code.undo_refactor`
  (`SPC c R`) undoes a refactor with either keys.
- Rename (`F2`, `SPC c r`) starts from the whole name under the cursor --
  selected, with standard keys, so typing replaces it; Ctrl+Backspace
  deletes a word in one-line prompts.
- A snippet's previous field is Shift+Tab (and Ctrl+K with Vim keys: with
  standard keys Ctrl+K stays the leader).
- The Search page fits a narrow pane: its toggles go under the field and
  its scopes wrap.
- Find references says how many there are and the key for the next.
- The keys page is a buffer of its own, with no file behind it.

### Fixed

- Following the agent (`SPC a f`) goes to the line it changed, not only the
  file, and scrolls there: the pane beside the dock moved its cursor but,
  without the focus, never scrolled to it. When the agent writes -- through
  Fenix, or to disk itself as Claude Code does -- it goes to the first line
  the write changed; before that, to the line it last read there, as an
  agent's edit seldom names one. A later update to the same edit doesn't
  pull the view back. With the dock across the whole window, `SPC a f` says
  there's no pane beside it to follow in, and follows in any pane that isn't
  the dock's.
- A folder opened as the project from outside (`fenix <folder>`,
  `--project`, `fenix/openProject`) gets a workspace of its own, as `SPC p p`
  gives it, and stays the project once a file in it is open -- a folder with
  no `.git` or `Cargo.toml` stopped being the project then.
- A file in the project has its breadcrumb from the project, however the
  project's folder was spelt (`\\?\`, a drive letter's case), not its whole
  path.
- The agents' tool cards show a file in the project from the project, and
  one elsewhere from `~`, not the whole path the agent gave.
- `settings.toml` loses a table once its last setting is unset (no bare
  `[appearance]` left behind); the comment at the top of the file stays
  there.
- Enter on an indented blank line kept no indent for the next.
- Task Output could show a program's stdout before stderr it had written
  earlier (`cargo test`'s `Running …`).
- Completion opened when the cursor merely moved after a word; with
  standard keys it followed every arrow, and Escape didn't close it.
- The Search page went on following F3 after references replaced its list.
- The sidebar's Git badges stayed as they were after a save, a commit or
  a change made in a terminal.
- A problem's underline at the end of a long line could be drawn over the
  pane beside it.
- Save and delete messages named files by their whole path, the question
  cut off at the prompt's edge.
- With standard keys, the debugger's drawer, the agents' dock titles, the
  Git and review popups, notification cards and the modeline's Git
  operation said Vim's keys (`SPC u e`, `K`, `]h`).

## [1.4.0] - 2026-11-08

### Changed

- Pages: a page's tab has its icon and plain name (Settings, Search · HEADER,
  Git · orbit-ground, Log · master) rather than `*settings*`, and a page starts
  right under its tabs, with no breadcrumb row.
- Settings: whole names, switches for what's on or off, a stepper for the value
  being changed, values on fields, and whether each is changed or the default.
  The setting selected opens with what it does and its key in `settings.toml`;
  the categories are a card with their counts, and you and the project are
  chips.
- Git status: the branch, where it stands against its upstream and the changes
  are chips; each section is a card with its count, each file shows its status
  on a badge, its name before its folder and the lines it adds and removes
  (read once a refresh), and an open diff is a well inside its card. With
  changes but nothing staged, the page says how to stage.
- Search: the query, the replacement and the files in input boxes, case, word
  and regex as toggles that show when they're on, the scope as chips, each
  file's results on a card with its count, and matches on a chip.
- Git log: the graph is drawn rather than typed in `*`, `|`, `\` and `/`:
  each branch a line in its own colour, a commit a dot (a merge a ring, HEAD
  ringed), and a merge or a branch's end a rounded bend, a row a commit with
  no rows of connectors between. The lanes run on through a commit opened to
  its files. With many branches at once the lanes close up to fit a fifth of
  the page and the furthest share its edge; each commit's text starts just
  past the lanes in use near it. Branches and tags as chips, the author's
  initials on a badge in a column of their own and the hash quieter; the
  commit the cursor is on opens under it with its author, when, and its whole
  hash.

- Panels: the window is a tray, and the panes, the sidebar, the terminal and
  the docks sit on it as rounded panels a small gap apart, with no lines
  between them. Dragging between two panes still resizes the split. The panel
  with the keyboard has a quiet edge in the mode's colour, when there's more
  than one to tell apart. `appearance.panels = "flat"` keeps the look from
  before: edge to edge, with lines between the panes.
- Themes work out three more surfaces from their own colours: the `tray`
  between panels, a `card` and an `input`. Each steps away from the page
  only as far as keeps the theme's text at its contrast; a theme file can
  set them itself, under `[surfaces]`.
- The agents' dock: tool calls in a row are one card, what you wrote is on a
  card of its own, and a question the agent asks is an outlined card with an
  answer a line, each on its key's cap. The prompt under it is drawn as a
  box you type in, and the state beside the agent's name is a chip.
- A question the agent asks takes `j` and `k` to move between its answers,
  and Enter to give the one they're on, as well as `y`, `Y`, `n` and the
  numbers from anywhere.
- The debug drawer: the step keys are on caps in its header beside the
  session's state, each column is a card -- the one with the keys outlined
  -- and the evaluate line is a box. It's a row taller, and each column
  shows nine rows.
- The values the debugger writes at the ends of lines are on chips, a
  changed one in ember.
- Every page's key strip shows its keys on caps.
- Terminals start PowerShell 7 (`pwsh`) on Windows when it's installed, else
  Windows PowerShell as before, without its banner; `terminal.shell` names
  another shell and its arguments (`bash -l`, a quoted path).
- Terminals draw in the theme's own colours: the 16 ANSI colours come from
  its Git and syntax colours, its text and its page, unless the theme file
  lists its own (`[terminal] ansi`). Bold, dim, italic, underline and inverse
  are drawn, so PowerShell's menu completion shows the item it's on and its
  suggestions read as quieter than what you typed.
- Pickers float: every picker opens as a card over the dimmed window rather
  than taking over the pane, its matches lit in the theme's accent and its
  keys in a footer on caps. Every picker, the command picker and the `SPC`
  menu are the same card, centred in the window, so going from one to
  another doesn't move it; its rows are taller than the editor's lines, with
  a gap before each section, and commands and the menu's groups have their
  area's icon. Enter, Esc, `C-n`/`C-p`, the arrows, Tab and
  `C-v` are as before.
- The file picker shows each file's icon, its name then its folder, the files
  opened lately first (under *Recent* while nothing's typed), and the first
  lines of the selected file beside the list when the window is wide enough
  (read once per selection, 64 KB at most).
- The command picker (`SPC :`) names each command by its area and a short
  name (`Git › Blame`) with what it does beneath and its keys on caps. A name
  or an area is matched before a description, which is matched by whole
  words; the commands run lately come first, then an area's main command
  (`SPC g g` for Git) and those with the fewest keys, and a query that names
  an area shows its commands under it and the rest under *Elsewhere*. A command that
  can't run here -- XML's outside XML, the debugger's with no session -- is
  dimmed with why, last. Beside the list, the selected command's keys, where
  it is in the `SPC` menu and its id; `C-y` copies the id.
- The `SPC` menu (and the local leader's) is the same floating card: the
  chords used lately, the groups with how many commands each holds, and the
  commands, with `:` to search them all by name. Vim's prefixes (`g`, `z`,
  `]`, `[`) show in a slim hint bar above the modeline instead -- or at the
  top when the cursor is near the bottom -- so it never covers the line
  being edited. `which_key.delay_ms`, Backspace and paging are as before.

### Added

- Copy and paste in terminals: drag across the text to select it,
  `Ctrl-Shift-C` copies and `Ctrl-Shift-V` pastes, and a right click copies
  the selection or pastes when there's none. A paste is bracketed when the
  program asked for it.
- Terminals send the keys line editors bind, as xterm does: `Ctrl`, `Shift`
  and `Alt` on the arrows, Home, End, Page Up and Down and Delete (PowerShell's
  `Ctrl-Left` and `Ctrl-Right` by word, `Shift`-arrows selecting),
  `Ctrl-Space` (PowerShell's menu completion), `Shift-Tab`, `Ctrl-Backspace`,
  `Alt` combinations, F1-F12, and the arrows' application mode. While a debug
  session runs, F5, F10 and F11 still step it.
- In a terminal, a double click selects a word (a path or URL whole), a triple
  click the line, and a selection stays on its text as output scrolls.
  Holding `Ctrl` over a link underlines it and shows a hand.
- A terminal in a pane is titled with what it runs and where (`terminal 1 ·
  pwsh · orbit-ground`), and the panel says the same on the modeline; a shell
  that marks its prompts (`OSC 133`) adds `· running` while a command runs.
- `Ctrl`-click on a `path:line:col` in a terminal -- a compiler's error, a
  stack trace, PowerShell's `At C:\x.ps1:12 char:5` -- opens the file at that
  line beside the terminal; on a URL, in the browser. Relative paths are read
  from where the shell says it is (`OSC 7`, `OSC 9;9`), else where it started.

### Fixed

- Text is drawn in the theme's own colours. It used to come out darker than the
  theme file said on every machine (Orbit Dark's `#bb9af7` keywords as
  `#6142b2`), and with less contrast than the themes are tested for.

- A jump lands in the middle of the window rather than on its last row: a
  symbol picked (a language pack's `SPC m s`), a search result, `gd`, the
  jumplist, a path followed from a terminal. One already on screen stays
  where it is; a step past the edge (`j`) still scrolls a line.
- A terminal's ANSI black is a grey that reads on a dark page, and the
  bright colours are the same hues, livelier, rather than washed towards
  white.
- The agents' dock: the thread's title is in its title bar once, not again
  as the page's first line; the agent's state, mode, model and usage go on
  to a second row in a narrow dock instead of off its edge; and the prompt
  box shows only what you've written, without line numbers or `~` rows.
- The debug drawer: a column with nothing in it says why in full, wrapped
  in the column, and the selected row's value, when its column cut it, is
  shown whole on the drawer's bottom line.
- Pages keep inside a narrow pane, down to a third of a laptop's screen:
  their headers' chips, titles and notes are cut or left out rather than
  running off the edge or over each other, and a pane under 40 columns is
  no longer laid out as if it were 40. In a narrow pane Settings shows its
  settings at the whole width, and Tab trades them for the categories;
  Extensions closes up its tabs; Agent usage drops the cache, time and token
  columns; a section heading is cut to its width (the Snippets preview's ran
  off the page at 80 columns).
- A page's modeline names it as its tab does (`Log · fenix`, not
  `*log: fenix*`), without the line and column of a caret it doesn't have,
  and the modeline never ends on a separator. A pane too narrow for its tabs
  is titled the same way.
- Git status shows an untracked folder as `notes/`, lined up with the files,
  rather than a blank name and the folder a cell further on.
- The Log's tab names what it follows -- the branch (`Log · master`), the
  file (`Log · main.rs`, `Log · a.rs:3–9`) or every branch -- rather than
  the repository.
- Settings: stepping a setting back on to its default takes it out of
  `settings.toml` rather than writing the default there and counting it as
  changed; one that overrides an inherited value still writes it.
- `SPC /` with a Search page open selects the last query, so typing
  replaces it rather than adding to it; an arrow keeps it to edit.
- The agents' dock: a question the agent asks takes the cursor when it
  comes, even when you'd moved up the thread, and the answer `j`, `k` and
  Enter are on is lit across its row. A page is never scrolled past its
  end, so a dock that grows shows the cards above rather than blank rows.
  The prompt's title (and any pane's) is cut with a "…" in a narrow dock
  rather than at its edge, an empty thread's hint wraps, and the modeline
  calls the prompt "Agent prompt", not `*agent prompt*`.
- `SPC b b` is the same card as the file picker: each buffer's icon, its
  name then its folder (in the project, else from `~`) or its tab's name,
  and `unsaved` at the right; Home and the empty scratches are listed once.
- The panel terminal, from Home or a page with no project, starts in the
  folder of the file used last rather than Fenix's own.
- The `SPC` menu: its count of commands is the command picker's; *Recent*
  lists a command once, with its area's icon; a section's heading is never
  left at the foot of a page with nothing under it.
- A file outside any project has `C: › Users › …` as its breadcrumb, not
  `C: › \ › Users`.
- Every pane showing Home has the logo, not only the first.
- The debugger's trail ribbon gives the breadcrumb back once the session
  has ended; `[t` still goes back along the trail.
- `fenix <folder>` opens the folder as the project, as `--project` does,
  rather than trying to open it as a file.
- The `SPC` menu's local leader (`m`, mode) has an icon like the rest.

## [1.3.0] - 2026-11-06

### Added

- The window title says which Fenix it is: `orbit-tools — Fenix 1.3.0`.
- A pipeline's step can be a command: `run = "cargo test"`, with no agent in
  it. It passing moves the run on, and `on_failure` sends its output back to
  an agent's step to be fixed, for `max_rounds` rounds.
- Four more built-in pipelines on `SPC a P`: *Diagnose, fix, review*, *Tests
  first, build, review*, *Plan a refactor, carry it out, review*, and *Review
  what's changed*, a review of what isn't committed.
- `fenix-hangs.log` now says which GPU and driver are in use, when the machine
  slept and woke, what happened to the window's surface and device, and any
  panic. A freeze of 30 seconds or more leaves `fenix-hang.dmp` beside it, with
  every thread's stack.
- `WGPU_BACKEND` (`dx12`, `vulkan`) chooses the graphics API.
- Code screenshots (`SPC c s`, `code.screenshot`): the Visual selection's
  lines, or the file, drawn as a picture in the theme's syntax colours and
  your font -- a window with rounded corners, a soft shadow and a title
  bar with the file's name, on a gradient -- at twice the size for a
  sharp retina image. Tabs are expanded, trailing spaces and the shared
  indentation removed, long lines wrapped or cut. It's copied to the
  clipboard and saved as `fenix-<file>-<lines>-<time>.png`; the
  notification opens the image or its folder. `SPC c S` highlights the
  selected lines among those around them. `screenshot.*` settings choose
  the background, line numbers, title bar, scale, padding, width and
  folder.

### Changed

- The agent writes a commit message from the commit box: `A` in Normal mode,
  while the box is empty, fills it from what's staged. `SPC a c` is gone, and
  the message no longer goes to the clipboard. With text in the box `A` stays
  Vim's append; clear the box to ask again.
- Extension API 1.4: `compose_with_ask`, a compose pane that `A` has the agent
  write, over an untouched template too. The Review extension uses it for a
  pull request's description and your review's summary.
- An agent's form is answered a field at a time: a picker for its choices,
  with *something else…* to type your own, and the prompt line for the rest.
  The card shows the choices and each field's description, and offers `Y`
  only when the defaults make an answer.

- A pipeline's gate stays open: write to the step for another round, as many
  as you want, and `y` hands off when you're happy. The built-in pipeline's
  build now stops at a gate too, each time, so a run no longer finishes
  unattended.
- A pipeline's step that was to change files and changed none asks before
  going on, rather than handing the next step nothing to review. A step with
  no mode of its own doesn't stay in the plan mode a session started in.

### Fixed

- A turn on an earlier step's thread no longer counts as the current step
  ending, which moved the pipeline on by mistake.
- Every `fs/write_text_file` showed as failed on agents that read responses
  strictly, Devin among them, though the file was written: Fenix answered
  `null`, not the object ACP says. `terminal/kill` and `terminal/release` too.
- An agent's form whose field names aren't plain words, `Data scope` say,
  could never be sent: it was edited as TOML, and they aren't TOML keys.
- Choices spelled `anyOf`, or titled with `enumNames`, are read as choices.
- A window whose GPU device is lost, as can happen over a long sleep, recovers:
  Fenix sets up everything it draws with again, in about a second, with nothing
  lost. Before, the window never drew again and Fenix had to be killed.
- A language server, agent, debug adapter or shell that stops reading can no
  longer freeze the window. Writing to one waited for it to read, on the UI
  thread; now that happens on a thread of its own.
- Closing a language server no longer waits on the processes it started, which
  froze the window for as long as they ran; a server started through a shell
  or `npm`'s shim now goes with everything it started.
- An extension's call isn't failed for a deadline missed while the machine was
  asleep.

## [1.2.0] - 2026-11-06

The notifications release: toasts and a history, folding, the mouse in
the editor, a thread per workspace and what agents use; extension API
1.3; and the fixes since 1.1.0.

### Added

- The mouse in the editor: a click puts the cursor on the glyph clicked,
  dragging selects (and scrolls past the pane's edge), a double click
  selects a word and a triple the line, Shift-click extends, Alt-drag
  selects a block. The border between splits drags to resize them, and a
  tab drags onto another pane, or a pane's edge to split it. A right
  click opens a menu of what can be done there -- in the text, or on a
  tab -- with each item's key beside it. The pointer resting on a symbol
  shows its hover and its problems (`editor.mouse_hover`,
  `editor.hover_delay_ms`).
- Notifications, in the manner of Dunst: toasts in a corner of the window
  with an urgency, actions and a timeout counted only while Fenix is in
  front; a history (`SPC o n`), do not disturb (`SPC t q`), rules per
  source, and the system's own notifications while Fenix is away
  (`[notifications]` settings, `notifications.test` to see them).
- An agent's finished turn, its question or its login, and a task that
  took a while or failed, notify (`notifications.agents`,
  `notifications.tasks`).
- Extension API 1.3: `notify-with` and `notify-dismiss`.
- `fenix --notify` and the control channel's `fenix/notify`: a
  notification from a script or a tool.
- Folding as Notepad++ has it: fold markers in the gutter to click,
  Vim's `za zo zc zO zC zR zM zr zm zj zk zx`, `⋯ N lines` on a closed
  fold, folds by indentation where there's no syntax tree, and folds kept
  with the session (`editor.fold_markers`).
- Agents can read what a terminal pane shows (`terminal_output`) and
  where you've been (`recent_locations`: the jumplist and your marks).
- Each workspace keeps its own agent thread: the dock follows you and
  shows the thread of the workspace you're in, while the others work in
  the background; `SPC a T` lists every thread at work, anywhere.
- What the agents use: turns, time at work, and the tokens and cost they
  report (Claude Code's tokens and cost, Codex's tokens), per agent and
  thread, on the modeline (`agents.usage.modeline`) and by day on
  `SPC a U`, with a daily budget that notifies at 80% and 100%
  (`agents.usage.daily_budget`).

### Changed

- The arrow keys are `hjkl` in Normal and Visual mode and after an operator.
- The Search page shows a match beside it once the selection has rested on it
  for a second, so going down the results no longer opens every file on the
  way. `Enter` still opens at once.
- CI caches its dependencies, runs the Windows tests and lint as two
  jobs at once, and no longer runs twice for a branch's pull request;
  dependencies get line tables only in debug builds, and there's a
  `release-fast` profile.

### Fixed

- A launch that reached a Fenix on its way out, one just killed say, ran
  without a control channel for as long as it lived, so `fenix file.rs` and
  `fenix --notify` couldn't reach it. It now waits and takes the channel.
- The wheel over a pane without the focus scrolls what's drawn at once,
  not at the next click there.
- A match the Search page shows beside it is scrolled to, not left below
  the top of the file.

## [1.1.0] - 2026-11-05

The agents and MCP release: Fenix's tools for coding agents in toolsets,
with rules for what each may do; pipelines of agents; drafting with
agents; extension API 1.2; and the fixes since 1.0.1.

### Added

- Coding agents can ask more of Fenix through `fenix --mcp`: definitions,
  references, hover and symbols from the language servers for any file,
  an open file's text with its unsaved edits, and where the debugger is
  stopped. With `agents.mcp.fenix_write` they can evaluate in the
  debugger too.
- Agents Fenix starts are told to prefer those tools
  (`agents.mcp.fenix_brief`), and use the ones that only read without
  asking (`agents.mcp.fenix_auto_read`).
- Extensions can offer agents tools (`contributes.agent_tools`).
- `agents.mcp.servers` takes the address of a running MCP server, over
  HTTP or SSE, as well as a command.
- The control channel has what these use: `fenix/buffer.read`,
  `fenix/lsp`, `fenix/debug.state`, `fenix/debug.evaluate`, `fenix/tools`
  and `fenix/tools.call`.
- Fenix's tools come in toolsets (`core`, `lsp`, `refactor`, `git`,
  `search`, `syntax`, `tasks`, `debug`, `commands`, and one per
  extension). An agent is shown those that fit the project, can turn on
  others itself (`fenix_toolsets`, `fenix_call`), and
  `agents.mcp.toolsets` adds or removes some.
- What Fenix's tools may do is decided per class (read, show, edit,
  run, external), toolset or tool (`agents.mcp.allow`: allow, ask or
  deny). A project's rules can only be stricter. When a tool is asked
  about, Fenix asks you itself, as a card in the agent's thread, whatever
  mode the agent is in: once or for the thread. MCP clients Fenix didn't
  start may only read and show unless `client:` rules say otherwise.
- Agents can ask the language servers for implementations, call and
  type hierarchies, signature help and code actions, and have them
  rename, apply a code action or format: every edit goes to Agent
  changes, as the agent's own do.
- Agents can drive the debugger: list launches, start one, set and
  clear breakpoints (with conditions and log messages), continue, step,
  run to a line, pause and stop. Each answers at the program's next
  stop, with its stack and variables. `SPC u A` clears the breakpoints
  agents set.
- Agents get Git through Fenix (`git_status`, `git_diff`, `git_log`,
  `git_show`, `git_blame`, `git_stage`), a project search that sees
  unsaved text and a replace whose edits you review, the syntax tree
  (`syntax_node`, `syntax_query`), and tasks they can wait for:
  `run_task` answers with the task's problems, tests and output
  (`task_output` for the rest).
- `fenix --mcp` offers MCP resources (an open file as it stands, the
  problems, the selection, the debugger's stop, the repository's state,
  the last task's output, and extensions' `agent_resources`), with
  subscriptions that say when one changes, and prompts (`fix_diagnostic`,
  `explain`, `review_changes`, `write_tests`, and extensions'
  `agent_prompts`). An extension's tool tells the agent its progress,
  and an agent's cancelling reaches the extension.
- Fenix's MCP server over HTTP, for clients that only speak HTTP:
  `agents.mcp.http` keeps one running on this machine, or
  `fenix --mcp --http <address>`. Clients present the token
  `fenix mcp token` prints, and follow the `client:` rules.
- Pipelines (`SPC a P`): a prompt run through agents in turn. Fenix's
  own plans (with a gate where you approve the plan), builds, and
  reviews, sending the review's findings back to be fixed. Each step is
  a thread with its own agent, mode and toolsets; their changes are one
  review. Your own go in `pipelines/*.toml`, or a project's
  `.fenix/pipelines/`.
- `SPC a c` with the commit composer open writes the agent's message
  into it as it comes, in the project's style: its recent commits, a
  commit template, and CONTRIBUTING.md's rules on commits go along.
- `SPC h a` lists every call agents made to Fenix's tools, with the rule
  that applied.
- `fenix --mcp` tells its client when its tool list changes, passes
  cancellations on to Fenix, and speaks MCP revisions 2024-11-05 to
  2025-11-25.
- The control channel's `fenix/agent.*` methods: what `fenix --mcp`
  calls, each for the thread its bridge speaks for (`client.thread` in
  `fenix/hello`).
- An agent can ask you for something as it works (ACP's
  `elicitation/create`): a form, shown as a card in its thread. `y` opens
  it in a compose pane, a line per field saying what it takes, checked
  before it's sent; `Y` sends its defaults, `n` declines, `x` cancels.
  One that asks you to sign in somewhere gives a link: `y` opens it in
  your browser, and the card says when the agent hears it's done.
- Pipelines: the dock's title says which step is running
  (`plan ✓ → build ● → review`), `[s` / `]s` go between the steps'
  threads, `e` at a gate edits what's passed on before it goes, and the
  review's findings show beside the hunks they're about in Agent changes.
- `SPC c i` goes to where the trait, interface or method under the
  cursor is implemented (listed when there are several), and `SPC c h`
  lists who calls the function under the cursor, as `gr` lists
  references.
- A breakpoint a coding agent set has a gutter shade of its own, kept
  across restarts, so you can tell it from yours; `SPC u A` clears them.
- The modeline names the MCP clients connected to Fenix over HTTP
  (`agents.mcp.http`) while they are.

### Extension API 1.2

Everything 1.2 adds is a new import, or a new export Fenix calls only
when an extension has it, so an extension built for 1.0 or 1.1 runs as
it did.

- An agent tool says what it may do (`class`: `read`, `show`, `edit`,
  `run`, `external`), how long it may take (`timeout_ms`, 30 seconds
  unless it says, up to 10 minutes) and whether it's offered by default
  (`default`). Its class must fit its permissions; a tool without one is
  `run` when it `writes`, else `read`.
- A tool call's deadline holds, an answer given later included: past it
  the agent gets an error and the extension hears `service-cancelled`.
  An extension that stops answers every call it had.
- A long tool says how far it's got (`service-progress`).
- An extension's pages go before its tool calls and events: a slow tool
  no longer freezes them.
- `fenix/tools` lists only the tools of extensions that are switched on,
  with each one's class, toolset, deadline and whether it's offered by
  default; a stopped extension's tools are marked stopped.
- `agents::ask_with`: an ask with attachments Fenix reads (a diff,
  commits, a file with its unsaved edits, the selection, the problems,
  text), a structured answer held to a JSON Schema, its draft as it's
  written (`agent-ask-progress`), a thread kept or hidden, a timeout, and
  a handle to cancel it. An ask runs in the agent's most restrictive
  mode, and a file its turn changes anyway is put back
  (`answer.reverted`). The first ask that sends code asks you, once per
  extension and agent (`agents.forget_ask_consent` asks again).
  `agents.ask.agent`, `agents.ask.model` and `agents.ask.show` choose the
  agent, the model and whether the thread stays.
- `[[contributes.agent_resources]]` and `[[contributes.agent_prompts]]`:
  what an extension offers agents to read, and prompts.
- A tool's description is at most 300 characters and its schema 2 KiB,
  for an extension built for 1.2.
- `SPC p r` runs the test the cursor is in, alone, in Task Output: a
  Rust `#[test]` (by its whole module path, in its package and test
  binary), a pytest test or test class, or a Go `TestXxx`. `SPC p T` runs
  it again. (#55)
- `SPC q r` restarts Fenix where you are, the session and unsaved text
  kept: what an extension installed or switched on since start, or a
  setting read only then, needs. The Extensions page and its messages
  say so. (#40)

### Changed

- `agents.mcp.fenix_write` and `agents.mcp.fenix_auto_read` are read as
  the rules they meant (`edit` and `run` allowed; `read` asked about),
  and `agents.mcp.allow` takes their place.
- What a coding agent says reads as Markdown rendered, in the agent
  panel: headings, emphasis, inline code, lists, quotes, tables, links
  and highlighted code blocks, laid out as the reading view lays out a
  note. Yanking a message (`y`) still copies the Markdown it said.

### Fixed

- Installing a code extension that asks for more than its sandbox
  (network, programs, secrets, your coding agents...) shows what it
  asks for and waits for your yes (#41).
- A file is open once, however its path is spelled: on Windows a file
  reached as `\\?\C:\a.rs` (from Home, the recent files or a restored
  session) and as `C:\a.rs` (from the finder or a language server) opened
  in two tabs that disagreed. (#56)
- A very long line, such as 8 MB of JSON on one line, no longer hangs the
  window: only what a row can show is highlighted and shaped. (#57)
- `Ctrl-O` in Insert runs one Normal command and comes back to Insert, as
  in Vim, rather than jumping back to another file still in Insert. (#58)
- Visual mode has text objects (`viw`, `vip`, `vi(`), `o` for the other
  end and `J` to join; `A` in a block appends on every row, a block `c`
  reaches every row, and a block yanked or deleted pastes as a block. (#59)
- Ex commands take ranges and line numbers (`:36`, `:.,$d`, `:%sort`),
  and `:d`, `:y`, `:m`, `:t`, `:j`, `:>`, `:<`, `:norm`, `:e`, `:sp`,
  `:vs`, `:bd`, `:bn`, `:bp` and `:only` work. A command Fenix doesn't
  know says "Not an editor command" instead of doing nothing. `:s` and
  `:g` read Vim's patterns (`\(`, `\+`, `\v`), and `&` and `g&` repeat
  the last `:s`. (#60)
- Text in any encoding opens as text and saves as it came: a UTF-16 or
  Latin-1 file no longer opens in the packet decoder or the hex view, and
  a UTF-8 byte order mark is kept rather than shown. `SPC f E` reads a
  file again as another encoding, and the modeline says which it is. (#61)
- The PDF reader works once its extension is installed: PDFium now comes
  with Fenix, in the zip, the installer and the Linux packages, rather
  than a PDF opening on a blank page. (#62)
- In Visual mode a count applies to the motion after it: `v3l` selects
  three more columns and `3G` goes to line 3. (#68)
- One huge unsaved file no longer stops the session being saved: its
  text stays in its recovery file, and Fenix says so. (#69)
- `cc` and `S` keep the line's indent, as `o` and `Enter` do. (#70)
- `Enter` ends the line when there's nothing to complete, rather than a
  completion popup opened on a trigger character taking it. `Tab` and
  `Ctrl-Y` still accept. (#71)
- The debugger says why an adapter refused: lldb-dap's reason for a
  failed `SPC u e` (`error: use of undeclared identifier ...`), from the
  error's details, instead of "the adapter refused, without saying why".
  (#32)
- A debug session that has ended no longer blocks starting one in another
  project ("debug session belongs to another project"): the new one
  replaces it, as it does in the same project. (#31)
- A Rust panic in Task Output is a place to go: `SPC p n` opens the
  file and line it names (`panicked at src\lib.rs:89:9`), not an empty
  buffer named for the whole line, and `Enter` on any line of Task Output
  that names a `path:line:col` goes there. (#19)
- `SPC f f` on a file that doesn't exist yet opens a new file by that
  name, rather than a `[No Name]` buffer with the path lost, and `SPC f s`
  creates it, and any folders it's in. (#18)
- `fenix/open` answers `-32602` with the reason for a path it can't
  open (an empty one, a folder, a file in a folder that doesn't exist),
  and opens nothing, rather than `{}` and a `[No Name]` tab. A new file
  in a folder that exists opens as `SPC f f` opens it. (#39)
- Paths read as you'd write them on Windows, with no `\\?\` and one kind
  of separator: in the refactor preview and its messages, the projects
  Fenix switches to, launch configurations handed to an extension
  (`${file}`, `${project}`), and the control channel (`fenix/state` said
  `...\ledger\src/main.rs`). (#38)
- A language server that never answers `initialize` no longer shows
  "starting" for good: after 30 seconds Fenix stops it and says so, with
  the last thing it wrote. Tool Status (`SPC l m`) lists each server that
  failed, why, and the last lines of its stderr. (#34)
- `fenix --help` lists the options (`--mcp`, the extension options and
  the rest) and `fenix --version` prints the version; both print and
  exit, on Windows too, rather than handing over to a running Fenix. An
  option Fenix doesn't know (`--projet`) is warned of. (#36)
- The commit composer, and any other blank one, opens in Insert, so what
  you type first is the message, not commands (`P` pasted the
  clipboard). One with text to edit (amend, reword) still opens in
  Normal. (#48)
- Finishing a merge (`SPC g x c`, or `c` on the Git page) commits with
  Git's prepared message (`Merge branch 'feature'`), opened in the
  composer to edit first, rather than with "Merge". (#45)
- "no known debug adapter" says where to look: the project's
  `tools.json`, an extension's tool on `PATH` (`SPC p h`), or a restart
  (`SPC q r`) for one installed since Fenix started. (#40)
- Completion no longer offers the word being typed (`clas` beside
  `class`), unless it's written elsewhere in the file too, so `Enter`
  accepts the word you meant. (#73)
- A picker closes once Enter has run what it picked: `SPC :` and a
  command that opens nothing of its own left a blank PICKER page, with
  keys going to the buffer behind it. With nothing matching, Enter keeps
  the query. (#30)
- A first setting saved to a new `settings.toml` goes after its header
  comment, not above it. (#51)
- The `"0` register holds the last yank (`yyjdd"0p` pastes the yanked
  line), and `"_` deletes without touching any register or the
  clipboard. (#26)
- Home opens on the file to resume when there is one, so the `Enter`
  its column shows resumes it rather than opening the file finder. (#49)
- `SPC g g` with a file from outside any repository in front (one left
  open after a project switch) opens the project's repository, or says
  that neither is in one, rather than nothing. (#47)
- In the Merge view, `o` and `t` on the header row, where the cursor
  starts, take the only conflicted file, as the hints above it say,
  rather than doing nothing. (#46)
- `SPC p t` lists each task once: an extension's and Fenix's own with
  the same name or command line are one row, the extension's. In a uv
  project Fenix's `pytest` and `ruff check` run through `uv run`. (#35)
- An idle window no longer copies the focused file's text and looks at
  the disk each frame to tell its language servers what they already
  know. (#74)
- The project wizard shortens a long path in the middle, keeping the
  project's own folder in view, rather than cutting off its end. (#53)
- Fenix's window comes up before its extensions do: one being let go
  while it's still loading -- starting again in another project -- is no
  longer waited for, nor are the language servers being stopped. An
  extension setting its language server starts again only that
  language's, and only when it changes, not every server of the project.
  With 40 extensions the window was held up for seconds. (#33)
- A language pack that starts with Fenix (`on_startup` and a context
  naming markers or languages) waits for a file of its languages, or a
  project of its markers, before it loads. `[activation]` can say so for
  any extension: `languages` and `markers`. (#33)
- Moving to another project starts again at once only the language
  packs for it; another extension that reads the project starts again
  there the next time it's used -- a command, a page, a service, its
  language server -- and carries on as it was if you come back first.
  Every extension used to start again at every move. (#33)
- An agent's `rename` and `apply_code_action` work with language servers
  that name document versions, as rust-analyzer does: every one was
  refused as stale.
- A pipeline's plan step stops at the plan: its agent's offer to carry
  it out no longer has it build everything, only for that to be put
  back and its summary passed on as the plan. Its gate says it's Fenix
  asking.
- A pipeline ends on the thread with its changes, so `SPC a r` finds them.
- There's one agents' dock, and it comes with you between workspaces, so
  a card an agent waits on stays in sight. Opening it in a second
  workspace made a second one that shared its thread: putting either
  away left the other a Home pane and a prompt, and the first lost its
  titles. A new workspace from the dock starts on Home, not on a thread
  with no prompt.
- A file an agent shows, or that's opened from outside, goes beside the
  dock, not over a thread and its cards.
- `SPC c i` and `SPC c h` say so when no language server runs for the
  file, instead of doing nothing.
- A window that hasn't drawn the editor 10 seconds after the splash
  handed over, still showing the splash, makes its surface again and
  asks for a frame, and says on stderr what was in the way (`fenix
  --console` on Windows shows it). (#65)
- Tool Status (`SPC l m`) agrees with the doctor and the sessions: it
  resolves each server and debug adapter as they do, an extension's
  included (the Rust extension's `lldb-dap`); a server installed off
  `PATH` (pyright in `~/.local/bin`) says where, not `[missing]`; one
  that's running is found, not `[missing, running]`; and Go's and Lua's
  servers have install hints. (#43)
- The project doctor names a project Fenix has no kind of its own for
  -- Zig, Ruby, PHP, Swift, Java, Kotlin, C#, Ada, Lua -- as the
  language pack whose markers it has calls it (`zig (Zig)`), not
  `(Project)`, on the page and in the copied report. (#52)
- `q` closes Tool Status (`SPC l m`) and Task Output, as it closes the
  other pages, rather than starting a macro; closing either (`q`,
  `SPC b d`) closes the workspace it opened in, and its title strip. With
  Task Output's workspace removed (`SPC TAB d`), the next task opens it
  again rather than running with its output shown nowhere; the Git,
  History and Merge views keep track of their workspaces as others are
  removed. (#29)
- With more tabs than fit, a pane's tab strip scrolls to keep the
  active tab in view, rather than leaving it past the right edge; and
  `SPC b b` lists a page by its title, as its tab does, not as
  `*scratch*`. (#50)
- While a terminal has the keyboard (`SPC o t`, or one in a pane), the
  modeline's mode says `TERMINAL` with `Ctrl-\ back to the editor`
  beside it, and the editor's caret is hidden behind the panel, so it's
  plain that keys, `SPC` included, go to the shell. (#42)
- An extension's page that couldn't be shown -- a `bad.pdf` that isn't
  a PDF -- says so on the page, with what went wrong, rather than going
  blank once the red message fades. (#75)
- An extension installed, switched on or off, or removed from the
  Extensions page is put in use at once, without a restart: its code
  starts or stops (its pages, language servers, tasks and checks with
  it), and its commands and keys come and go. Only its themes and
  languages wait for the next start, and the page and its messages say
  so. A setting read only at start (`agents.mcp.http`) is marked so, and
  saving it says `SPC q r` restarts now. (#40)
- An idle window stops drawing: the caret blinks for 30 seconds after
  the last key or click, then stays lit, rather than waking the window
  for every blink and fade forever; and an extension's moving layer (the
  Pets extension's pet walking) is drawn at most 30 times a second, not
  every frame the display can show. (#74)
- `SPC p t` says where each task comes from (`[Fenix]`, the extension
  that gave it, or `[tools.json]`) and its command line, so two of one
  name can be told apart. The project doctor (`SPC p h`) lists each tool
  once: where an extension checks what Fenix does (`rust-analyzer`,
  `Rust`), its row takes Fenix's place, and the summary counts it once.
  (#35)
- A language server is looked for and started off the UI thread,
  Windows' search of `PATH` included: a slow `PATH` (a network drive on
  it) or a server slow to start no longer freezes the window as a file
  opens. (#33)
- The explorer's `x` on an archive named in capitals (`Backup.TAR.GZ`)
  unpacks into a folder spelled as it is (`Backup`), not lowercased.

## [1.0.1] - 2026-11-03

### Added

- Linux packages with each release, a `.deb` and an `.rpm` beside the
  archive: Fenix in your applications menu and `fenix` on `PATH`.
- A [Scoop](https://scoop.sh) bucket, `tpedneault/scoop-fenix`:
  `scoop bucket add fenix https://github.com/tpedneault/scoop-fenix`, then
  `scoop install fenix`.
- The project doctor (`SPC l m`) checks that rust-analyzer can read the
  standard library: a `rustc` on `PATH` without its source (a standalone
  install ahead of rustup's) made it report errors that aren't there.

### Extension API 1.1

Everything 1.1 adds is something an extension asks of Fenix, so an
extension built for 1.0 runs as it did.

- `git-state`: the open project's repository (branch, commit, ahead and
  behind its upstream, conflicts), for an extension that asks for `git`
  events.
- `last-task`: the task that ended last, and its tests passed and failed
  when its output gives them (cargo, pytest, Jest, Vitest, `go test -v`).
- An extension may hear of agents' turns (`events = ["agents"]`) without
  `permissions.agents`. It's told a turn ended and how, but not the
  thread's title or what was said.

### Fixed

- The which-key menu no longer lists an extension's keys, with no label,
  when that extension isn't installed (`SPC g P` and `SPC g M`, the
  Review extension's).
- `q` in the Git graph view (`SPC g G`) closes it, as in the other Git
  views, rather than starting a macro recording.
- An extension's layer is drawn when its next frame is due: a model
  drawn a few times a second (the Pets extension's) moved only when
  something else redrew the window.

## [1.0.0] - 2026-10-31

The first release: a keyboard-first, GPU-rendered editor with Vim's
editing grammar and a `SPC` leader for everything else.

### Editing

- **Vim, for real**: motions, operators, text objects, counts,
  registers, macros, marks, the jumplist, `:s` with backreferences, and
  Visual char, line and block modes.
- **A `SPC` leader with which-key**: every command a short mnemonic
  sequence, with a popup of what comes next.
- Tree-sitter highlighting and folding; native snippets with fields,
  mirrors and transformations; structural reindentation.
- Staged, atomic saves; crash recovery for unsaved buffers; the session
  (windows, splits, cursors, scroll positions) restored at the next
  start.

### Projects and files

- A project hub, a new-project wizard with templates, and per-project
  settings, tasks, language servers and debug launches
  (`.fenix/settings.toml`, `.fenix/tools.json`).
- Fuzzy pickers for files, symbols and buffers; a Search page that
  searches and replaces across the project.
- A file explorer and file manager: marks, copy and move, archives, the
  Recycle Bin, hidden files on demand, bookmarks.
- Terminals in panes and a terminal panel, started in the project.

### Code intelligence and debugging

- LSP: completion, hover, diagnostics, code actions, rename with a
  multi-file preview, several servers on one file with their answers
  merged.
- A debugger in the code, over the Debug Adapter Protocol: breakpoints
  and the current line in the gutter, values written inline, a DEBUG
  mode with the usual F-keys, and a dock for the stack, variables,
  watches and the console.
- A task runner that reads the project's own tasks, with output you can
  jump from.

### Git

- A status page with hunk staging, commits and amends, blame, a commit
  graph, side-by-side compare, interactive rebase, conflict resolution,
  worktrees, and undo for Git operations.

### Coding agents

- Claude Code, Codex, Devin, Gemini CLI or any agent that speaks the
  Agent Client Protocol, in a dock beside the code: threads that come
  back with the session, `@` mentions, the commands an agent runs shown
  as it runs them, and every change it makes reviewable hunk by hunk.
- `fenix --mcp`: Fenix as an MCP server for agents, with the language
  servers, diagnostics and the open buffers.

### Extensions

- Sandboxed WebAssembly extensions on extension API 1.0
  (`fenix-extension-api`): pages, canvases, surfaces, decorations,
  language servers and debug adapters, sockets, HTTP, tasks, coding
  agents, each held to the permissions its manifest asks for.
- A signed registry and a store inside Fenix (`SPC h x`), with packs
  offered at the first start; data-only extensions for themes, snippets,
  templates, keymaps and languages.
- Code review for GitHub and GitLab, containers, an agenda that syncs
  with Jira, a notebook with Mermaid diagrams, a PDF reader, VNC
  consoles, language packs, and tools for Arduino, Tcl, SCOS-2000 MIB
  and CCSDS -- all in the store.

### And

- An interactive tutorial (`SPC h T`): editing, Fenix's pages, Git, and
  the extensions you install.
- Every setting on one page (`SPC ,`), in `settings.toml` underneath.
- The control channel: `fenix file:line`, and a JSON-RPC protocol other
  tools drive Fenix with.
- A Windows installer, for you alone or for everyone on the machine,
  and archives for Windows and Linux.

[Unreleased]: https://github.com/tpedneault/fenix/compare/v1.7.0...HEAD
[1.7.0]: https://github.com/tpedneault/fenix/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/tpedneault/fenix/compare/v1.5.2...v1.6.0
[1.5.2]: https://github.com/tpedneault/fenix/compare/v1.5.1...v1.5.2
[1.5.1]: https://github.com/tpedneault/fenix/compare/v1.5.0...v1.5.1
[1.5.0]: https://github.com/tpedneault/fenix/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/tpedneault/fenix/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/tpedneault/fenix/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/tpedneault/fenix/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/tpedneault/fenix/compare/v1.0.1...v1.1.0
[1.0.1]: https://github.com/tpedneault/fenix/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/tpedneault/fenix/releases/tag/v1.0.0
