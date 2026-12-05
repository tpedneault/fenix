# Features

Everything Fenix does, by area. For the keys, see
[Keybindings](KEYBINDINGS.md); for settings, see
[Configuration](CONFIGURATION.md).

Some of it comes from extensions, installed from the store (`SPC h x`)
or with one of the welcome's packs (`SPC h w`): each such section names
its extension. The rest is built into Fenix.

## Editing

- **Two key schemes.** Vim keys (the default): Vim's modes and editing
  grammar, and the `SPC` leader for everything else. Standard keys
  (`editor.keys = "standard"`, `SPC t k`, or the welcome's question): a
  traditional IDE's, modelled on VS Code's on Windows and Linux -- a
  file's text is typed into at once, Shift with a movement selects,
  Ctrl+C/X/V/Z/S, Ctrl+F, F12, F2, Ctrl+/ and the rest, Alt+click and
  Alt+Shift+drag, Ctrl+D, Ctrl+Shift+L and Ctrl+Alt+↑/↓ for more
  cursors (Ctrl+U takes one back; they come back with the session), Ctrl+Shift+K, Ctrl+L, Ctrl+Enter,
  Ctrl+T for the project's symbols and Ctrl+Shift+M for its problems,
  and the whole leader menu, every
  extension's included, on `Ctrl+K`. Both schemes run the same commands;
  hints and menus say the keys of the one in use. See
  [Standard keys](KEYBINDINGS.md#standard-keys).
- **Your own keys**: `keybindings.toml`'s `[[leader]]` and `[[keys]]`
  entries rebind or unbind any leader key or chord (Ctrl+S included), for
  either scheme or both; the palette's `Tab` binds the command picked.
- **Keymap flavours**: an extension of data alone can lay a set of
  chords over standard keys -- the store's JetBrains keys does -- between
  Fenix's and yours; an F-key it (or you) binds goes to that binding
  rather than the debugger. `SPC h ?` says whose each chord is.
- **Bringing your settings over** (`SPC h i`, or the welcome's first
  step): VS Code's `settings.json` and `keybindings.json` (and
  VSCodium's, Cursor's, Windsurf's...), a Neovim `init.lua` or
  `init.vim`, or a `.vimrc`, read into what Fenix would write -- font,
  theme, indent, wrap, line numbers, format on save, the key scheme and
  more, and key bindings whose commands Fenix has -- shown first, with
  what it has nothing for and why. Nothing is written until you say so,
  and your own settings stay unless you ask for them to be replaced.
  Vim and Neovim configs are read, never run: plain options, the colour
  scheme and maps of one chord to one command. See
  [Coming from another editor](COMING_FROM.md).
- **Line numbers** as you like them: `editor.line_numbers` (absolute,
  relative or off) when Fenix starts; `SPC t n` cycles them.

- **Modal editing**: Normal/Insert/Visual (char/line/block)/Replace (`R`)/Command
  modes, the standard motion set (`h j k l w b e ge gE 0 ^ $ g_ | + - _
  Enter gg G H M L f F t T ; , % { } ( )`), with `j`/`k`, `+`/`-`, `G`
  and `H`/`M`/`L` taking whole lines to an operator as in Vim (`dj`
  deletes two lines), operators (`d c y`, `gU gu g~ g?` for case and
  rot13, `gq`/`gw` to wrap lines at the text width -- `:set tw=N`, 79
  without -- keeping a comment's leader and a list item's indent, `> <`
  to indent, `!` to filter lines through a command, all composing with
  motions, text objects, searches (`d/foo<CR>`, `dn`, `d*`) and marks
  (`d'a`, `` y`a ``), plus the doubled `dd`/`cc`/`yy`/`gUU`/`g??`/`gqq`/`>>`/`!!`
  forms), `J`/`gJ`, `U` (every change on the last changed line, back),
  `gi`/`gI`, `iw`/`aw` text objects, numeric counts (`3dw`, `2dd`,
  `3ifoo<Esc>`, `2.` -- a count on `.` takes the place of the change's
  own), Insert's `Ctrl-W`, `Ctrl-U`, `Ctrl-H`, `Ctrl-R {register}`
  (`"`, `a`-`z`, `0`, `.`, `/`, `:`, and `+`/`*` the clipboard),
  `Ctrl-T`/`Ctrl-D` and `Ctrl-O`; Visual `Ctrl-A`/`Ctrl-X` and `g Ctrl-A`
  for a sequence. A suite of cases checked against real Vim holds them
  to its behaviour; [Differences from Vim](VIM_DIFFERENCES.md) lists
  where Fenix does otherwise. Yank/paste mirrored onto the OS clipboard (the
  unnamed register only -- `y`/`d`/`c` push to it, `p`/`P` pull from it
  first, so copying in Fenix and pasting elsewhere -- or vice versa --
  just works; in Visual mode `p` replaces the selection with it, leaving
  the replaced text on the clipboard as Vim does, and `P` replaces it
  while keeping the clipboard as it was), named registers (`"a`-`"z`/`"A`-`"Z` to select one for the
  next `y`/`d`/`c`/`x`/`s`/`p`/`P`, uppercase appends; `"0` the last
  yank, kept through deletes; `"_` the black hole), undo/redo, search
  (`/`, `?`, `n`, `N`, `*`, `#`) with every match lit as you type, a
  `[3/12]` count in the prompt and the modeline, smart-case (`\c`/`\C`
  force it; `search.smart_case`), and the highlight kept through edits
  until `Esc` or `:noh`; `:s` substitute with backreferences, previewed
  as you type (its matches lit, the count and the first changed line in
  the command line), `%`, `N,M` and `'<,'>` ranges, and the `c` flag
  asking at each match (`y n a l q`), indentation (`>>`/`<<`, auto-indent, `:set
  shiftwidth=N`). `'iskeyword'` is real Vim's own option, not a
  bespoke one: `w`/`e`/`b` and `iw`/`aw` treat `_` as part of a word by
  default (`testing_variables` is one word, real Vim's own factory
  default), same as `*`/`#`, which always search the whole
  underscore-inclusive identifier regardless of this setting (see the
  caveat below); `:set iskeyword-=_` narrows that to the snake_case-
  aware navigation some other editors (Doom Emacs's evil-mode among
  them) ship as their own default instead, so `e` on `testing_variables`
  stops at the end of `testing` -- `:set iskeyword+=X`/`iskeyword=X,Y`
  add to or replace the set outright. Persisted across restarts the
  same way `shiftwidth` already is.
- **`.editorconfig`**: a repository's `.editorconfig` sets the focused
  file's indent (spaces or tabs, how wide) and tab width as you move
  between files, and on save its line endings, charset, trailing
  whitespace and final newline -- one undo step. Sections, `root = true`
  and the specification's globs are honoured; a project's
  `.fenix/settings.toml` comes before it and your own settings after.
  `SPC f c` shows what applies and from where. See
  [CONFIGURATION.md](CONFIGURATION.md#editorconfig).
- **Macros** (`q{a-zA-Z}` to record, a second bare `q` to stop, `@
  {register}` to replay, `@@` to repeat whichever was last played,
  `3@a`-style count prefix): real Vim's own model, not a separate
  storage -- a macro is just a named register's text (Vim's own keycode
  notation, `<Esc>`, `<C-r>`, ...), so `"ap` pastes a recorded macro's
  literal keystrokes as text and yanking text into a register makes it
  `@`-executable. Recording captures every keystroke, including
  `SPC`-leader sequences and prompts, not just what reaches Vim's own
  motion/operator dispatch. A self-referential macro is bailed out by a
  depth/key-count guard rather than actually hanging, unlike real Vim.
- **Jumplist** (`Ctrl-O`/`Ctrl-I`): back/forward through recent cursor
  positions, recorded on `gg`/`G`/`%`/a confirmed search/`*`/`#` and on
  jumping to a symbol definition, a grep match, a quickfix entry, or a
  mark -- so jumping to a Tcl definition (`SPC m s`), a search hit
  (`SPC p s`), or a mark (`` `a ``) and hitting `Ctrl-O` takes you right
  back, even across files. A single global back/forward pair of stacks
  (like a browser's history), not real Vim's per-window circular list --
  a disclosed simplification.
- **Marks** (`m{a-zA-Z}` to set, `` `{mark} ``/`'{mark}` to jump --
  exact position vs. the mark's line's first non-blank, real Vim's own
  split): named position bookmarks that work across files, unlike real
  Vim's lowercase-is-buffer-local/uppercase-is-global distinction, which
  Fenix doesn't replicate -- every mark can jump to wherever it was set,
  any file. An operator takes the focused buffer's marks as its target
  (`d'a` by lines, `` y`a `` exactly), and ``` `` ``` / `''` go back to
  where the last jump left.
- **`SPC`-leader menu** with a live which-key popup showing available
  continuations as you type a sequence -- reachable from Visual mode as
  well as Normal, so e.g. `SPC c f` (indent the selection) can act on an
  active selection without leaving it first.
- **TODO comments**: `TODO`, `FIXME`/`FIX`/`BUG`, `HACK`, `WARN`/`XXX`,
  `PERF`/`OPTIMIZE`, `NOTE`/`INFO` and `TEST` are highlighted inside real
  comments (tree-sitter decides what a comment is, so a `"TODO"` string
  literal never counts), each family in its own color with a soft tint
  behind it; an `(owner)` and trailing `:` are part of the marker
  (`TODO(tom):`). `TODO`, `FIXME`, `FIXIT`, `HACK`, `XXX` and `NOTE` count
  as the first word of a comment line; the rest need the colon, since
  `// INFO is logged` is prose. `]t`/`[t` step to the next/previous one
  (count-aware), `SPC s t` lists the buffer's, and `SPC s T` lists the
  whole project's -- `rg` narrows the project to files that mention a
  keyword, then each is parsed so only comments are listed (plain-text
  and Markdown files are read line by line). The project list also
  becomes the quickfix list, so `SPC p n`/`SPC p N` walk it.
- **XML**: highlighting for `.xml` and the formats built on it (`.svg`,
  `.xsd`, `.xsl`/`.xslt`, MSBuild `.csproj`/`.props`/`.targets`, `.resx`,
  `.xaml`, `.plist`, `.wxs`, `.nuspec`, feeds, and more), plus `.dtd`.
  Typing `>` to finish a start tag inserts its end tag after the cursor
  and typing `</` completes the innermost open element; `%` on a tag
  jumps to its partner (bracket matching as usual everywhere else);
  `it`/`at` select a tag's contents or the whole element (real Vim's
  text objects, textual, so they work in any file); `gcc` wraps lines in
  `<!-- -->` (Markdown too); multi-line elements fold (`SPC c z`), appear
  in the breadcrumbs (`SPC c b`); `SPC c o` is an element outline
  labeled with each element's `id`/`name`/`key`; `SPC c F`/`SPC c f`
  reindent by element depth; `SPC c v` checks well-formedness and jumps
  to the first error (saving a malformed XML file also says so); `SPC c
  y` copies the element's XPath (`/project/dependencies/dependency[2]`).
- **Folding**, as Notepad++ has it and Vim's keys do it: a column in the
  gutter marks where a fold starts (`▾`) and where it's closed (`▸`),
  and a click on it opens or closes it; a closed fold shows its first
  line and how many it hides (`⋯ 12 lines`). `za`, `zo`/`zO`, `zc`/`zC`,
  `zR`/`zM`, `zr`/`zm` (a level at a time), `zj`/`zk` and `zx` work as in
  Vim. Folds come from the syntax tree (a grammar's `folds.scm`), or from
  the indentation in a file with none; they're kept with the session.
  `editor.fold_markers` turns the column off.
- **Soft wrap**: a line wider than its pane goes on under itself, broken
  after the last word that fits (inside a word only when the word alone
  is wider), at the pane's real width, so a resize or a split wraps again;
  each row keeps its last column for the cursor, so a line exactly as wide
  as the pane takes two rows. A continuation row keeps the line's indent
  (at most half the pane); the line number, gutter marks and fold marker
  are on its first row, a problem's message and a fold's `⋯ N lines` at
  the end of its last. `SPC t w` (`Alt+Z` with standard keys) turns it on
  or off for the buffer in front, until it's closed or Fenix restarts (it
  isn't kept with the session); `editor.wrap` is the default, Markdown,
  `.txt` and `.text` files wrap whatever it says (`editor.wrap_languages`,
  `editor.nowrap_languages`), and an agent's prompt wraps by default. `gj` /
  `gk` move by screen rows, as `↑` / `↓` do with standard keys and in
  Insert, where `End` stops first after the row's last word (or on its
  last char, when the row ends inside a word). Tables, diffs, Git pages, terminals, pages, Home and a side by
  side never wrap.
- **Code screenshots** (`SPC c s`): the Visual selection's lines, or the
  whole file (500 lines at most), as a picture in the theme's syntax
  colours and your font, drawn on the CPU: a window with rounded corners,
  a soft shadow and an optional title bar (three dots and the file's
  name), on a background of the theme's accent, one of four gradients,
  or nothing. At 2x by default; tabs expanded, trailing whitespace and the
  shared indentation removed; optional line numbers, as in the file; long
  lines wrapped or cut at `screenshot.max_width`. Copied to the clipboard
  and saved as `fenix-<file>-<lines>-<time>.png` in `screenshot.folder`
  (the Pictures folder), with a notification that opens the image or the
  folder. `SPC c S` highlights the selected lines, with
  `screenshot.context` lines around them.
- **Syntax highlighting** via tree-sitter for Rust, TOML, Markdown, JSON,
  YAML, Python, JavaScript/TypeScript/TSX, C, C++, C#, Go, Java, Lua, SQL,
  HTML, CSS, Bash, Tcl, Dockerfile/Containerfile, Batch (`.bat`/`.cmd`),
  XML, and DTD. HTML is highlighted as markup only: a `<script>` or
  `<style>` block's contents aren't read as JavaScript or CSS. Docker Compose files already
  get full highlighting for free via the existing YAML support -- no
  separate grammar needed. `Dockerfile`/`Containerfile` are detected by
  filename (they conventionally have no extension), including per-stage
  names like `Dockerfile.prod`. In Tcl, a bare word in command position
  is only colored as a command if it's actually known -- a built-in, a
  proc defined in the file you're looking at, or a symbols-file entry,
  matched with an optional leading `::` -- not just any word that
  happens to be first on a line. The word
  right after an ensemble command's own name -- `dict keys`, `string
  compare`, `info class methods` -- is colored the same way, restricted
  to the ensembles that are actually invoked as `command subcommand
  ...` (`after`'s one real exception, `after ms ?script?`, is excluded
  so a plain delay is never mistaken for one of its three real
  subcommands), including the handful that nest a second ensemble one
  level down (`string is alnum`, `binary encode hex`, `trace add
  variable`). An ordinary argument in the same position -- `dict set
  d k v`'s `k`/`v`, `info exists x`'s `x` -- is left alone. Markdown gets a real second
  pass beyond its own block structure (headings, lists, code fences):
  tree-sitter-md ships two grammars, and the block one only ever marks
  a span of prose with a bare `(inline)` node rather than parsing
  what's actually inside it -- bold, italic, inline code spans, and
  links are that second, inline grammar's own job, run as a genuine
  (if lightweight) language injection over each such span. Each reads
  as a distinctly colored token -- via color alone, not also a
  different font weight: making `**bold**` render in an actual bold
  typeface would mean threading a style flag through every function
  between a syntax capture and the glyph it becomes, several of them
  shared by every other language's own highlighting, for a purely
  cosmetic gain on one language -- more risk than the result was worth.
- **Colours from language servers** (semantic highlighting,
  `lsp.semantic_highlighting`, on): where a file's language server
  offers semantic tokens, code is coloured by what it knows, over the
  grammar's colours. That tells apart a parameter from a local, a macro
  from a function, an interface or trait from a type, and a constant
  from a variable; a mutable name is underlined. The grammar colours a
  file at once and the server's colours land on top when they arrive.
  While you type, the colours move with the edit until the server
  answers again, about a quarter of a second after you pause. Comments
  and strings keep the grammar's colours, except where the server marks
  code it has left out (an inactive `#if`), which greys as a comment.
  - Only the first of a file's servers that offers tokens is asked.
  - A file over 10 000 lines or 1 MiB is asked only for the lines in
    view, when its server answers that way. A file over 50 000 lines
    whose server can't answer for a range gets no server colours.
  - Themes may name `syntax.interface`, `syntax.parameter` and
    `syntax.macro`; every built-in theme does.
  - `lsp.semantic_highlighting_off` lists languages that keep the
    grammar's colours alone.
- **Inlay hints** (`SPC t i`, `lsp.inlay_hints`, on): where a file's
  language server offers them, what it would write into the code without
  it being there -- a variable's type after its name (`: Vec<String>`),
  a parameter's name before an argument (`count:`) -- drawn dimmed in the
  line. They take room as the debugger's values do, so the caret, extra
  carets, Visual selections and soft wrap all go by where the text is
  drawn, and nothing of them is ever in the file, copied or searched.
  - Only the first of a file's servers that offers them is asked, for
    the lines in view and a margin around them: again when the view
    moves past those, about a third of a second after typing pauses, and
    when the server says they changed. Until then they move with your
    typing: a type stays after the name, a parameter's name before the
    argument you type into.
  - A label is cut at 48 characters; a hint's tooltip and its edits
    aren't shown.
  - `lsp.inlay_hints_off` lists languages that show none; `SPC t i`
    turns them all off or on again (saved).
- **Code lens** (`lsp.code_lens`, off for now): what a file's language
  servers offer for a function, a test or a type, on a dimmed row of its
  own above it ("▶ Run | Debug", "3 references"). A click on one runs
  it, and `SPC c l` runs the cursor line's, or lists them to choose from.
  - Each runs as the server says: a command the server runs, the
    references list, or rust-analyzer's `cargo` run in Task Output.
  - Fenix says plainly when it can't run one; debugging from a lens
    isn't there yet.
  - Fenix offers its own "▶ Run test" over a Rust `#[test]`, a pytest
    test or a Go `TestXxx` where the server gives no run lens, with or
    without a language server (`lsp.code_lens_tests`), run as `SPC p r`
    runs it, in a trusted project. So with code lens on, a file of tests
    snaps a row at a time without sticky scroll, as any file with lenses
    does.
  - Lenses move with your edits and are refreshed after you pause.
  - `lsp.code_lens_off` lists languages that show none.
  - While a file has lenses, its pane snaps a row at a time rather than
    easing, and sticky scroll is off.
- **Bracket pairs by colour** (`appearance.rainbow_brackets`, off
  unless you turn it on): each `()`, `[]` and `{}` coloured by how deeply
  it's nested, a pair the same colour. They're the code's own brackets,
  read from its syntax tree, so one in a string or a comment is left
  alone; in a file of no language, every bracket counts. Code another
  grammar would read (an HTML page's `<script>`, a Markdown fence) is
  one token to the file's own, so its brackets aren't coloured. The colours are
  the theme's -- its `[brackets] colors`, one to six, or else its
  function, keyword and type colours.
- **Markdown list continuation**: pressing Enter or `o` on a `-`/`*`/`+`
  bullet or a `1.`/`1)` ordered item continues it onto the next line at
  the same indent -- an ordered marker increments by one (not renumbered
  through the rest of the list; CommonMark renderers only look at a
  list's first number anyway, so a "wrong" one past that point is
  cosmetic in the source and invisible once rendered), and a `- [ ]`/
  `- [x]` task item continues *unchecked* regardless of whether the one
  you just finished was checked. Enter on an empty item (nothing typed
  after its marker yet) leaves the list instead of repeating the marker
  forever. No per-file-type gate -- a list shaped like a list continues
  wherever it appears, the same "the text shape alone is the signal"
  posture bracket-depth reindenting (`SPC c f`/`SPC c F`) already has.
  `O` (open line *above*) doesn't get this -- it would need renumbering
  every ordered item from there down to stay correct, real complexity
  for a much rarer motion than Enter/`o`. `SPC c x` toggles a GFM task
  checkbox (`- [ ]`/`- [x]`/`- [X]`) on the current line. `SPC c o` is a
  fuzzy picker over every heading in a Markdown buffer, indented by
  nesting depth -- confirming jumps straight to it, the same shape
  `SPC s l` (fuzzy-find any line) already has, just filtered to
  headings. Gated to a detected Markdown buffer specifically, unlike
  list continuation/checkbox toggling: `#` means "comment," not
  "heading," in half the languages this editor highlights.

## Files and projects

- **Remote projects (preview)**: `SPC p R` opens a folder on another
  machine as a project, over SSH. Pick a host from `~/.ssh/config` or
  type `user@host`; Fenix connects with the system's `ssh` (your config,
  keys, agent and jump hosts as they are), asks on its prompt line
  whatever `ssh` asks (a password, a passphrase, a new host's key) once,
  and shows the machine's folders: `S` opens the one shown. From then on
  it's a project: the explorer and sidebar list it, `SPC SPC` finds its
  files (by the machine's own `git`), files open, edit and save there,
  and a file changed there while you edited it isn't written over
  (`:w!` keeps yours, `:e!` takes theirs). The modeline names the
  machine. A connection that drops is made again by itself; meanwhile
  your unsaved text stays, and a save says it couldn't. The explorer
  creates, renames, copies and moves there, and between the machine and
  this one; a delete there is for good (it has no Recycle Bin).

  Fenix copies a small helper program to `~/.fenix/remote/` on the
  machine the first time (Linux, x86_64 or aarch64; no administrator
  rights). It runs as you, only while connected, and listens on nothing.

  Terminals, Git and search work there too, by the same keys as for a
  local project:

  - A terminal (`SPC o t`, `SPC o T`) opened in a remote project is a
    shell on that machine, in the project's folder: your own login
    shell there, in a terminal of its own (`TERM=xterm-256color`), at
    the pane's size, with your login profile's `PATH`. It goes over the
    connection already open, so it asks nothing and starts at once.
    Closing it hangs it up, as closing any terminal does: what you
    started in it ends with it (a program started with `nohup`, or that
    starts a session of its own, keeps going). `terminal.shell` names a
    shell on this machine, so it isn't used there.
  - Git is the machine's own `git`, run there in the repository: the
    status page (`SPC g g`), staging and committing, diffs and the
    gutter's marks, the log, branches, stashes, rebases and the
    operation log, and the explorer's badges. Fetch, pull and push use
    the machine's credentials and config; nothing of yours goes there,
    and a remote that would ask for a password fails and says so rather
    than wait.
  - The Search page (`SPC /`, `SPC p s`, `SPC s s`) searches on the
    machine, with Fenix's own search engine (ripgrep's): the machine
    needs no `rg`, and only the matches come over the network. Open
    files are searched as they are here, unsaved edits and all. A
    replace writes the files there; `SPC s u` undoes it. `SPC s T`
    lists the project's TODOs the same way.

  Not there yet on a remote project: language servers, tasks, the
  debugger and agents. Files that aren't text open as text.

  What a preview means for trust, so you can decide where to use it:

  - Signing in is `ssh`'s. A new machine's key fingerprint is shown on
    the prompt line for you to compare; a key that has *changed* is
    refused by `ssh`, and Fenix says so.
  - A password or passphrase you type is kept in memory, never on
    disk, for as long as the connection is open, so that a reconnect
    doesn't ask again. Keys in an agent need no question at all.
  - The remote machine isn't given your SSH agent or your display,
    whatever `~/.ssh/config` says for the host.
  - The helper there is checked (SHA-256) when Fenix installs it, not
    each time it runs. It runs as your account on that machine, and is
    as trustworthy as that account: use this on machines you'd `ssh`
    into and edit on anyway.
  - A remote machine can't write outside a folder you copy from it to
    this one. It can, like any machine, give you files that aren't what
    they claim.
  - A remote project's `.fenix/` (its settings, its `tools.json`) isn't
    read at all yet.

- **File explorer**: one page, drawn at three widths -- the sidebar
  pinned at the left (`SPC e t`: names and status), a pane (`SPC f j`:
  names, status, size and age; splittable, closable with `q` or `SPC b
  k`, listed in `SPC b b`) and the directory picker (`SPC p a`, `SPC f
  e`), all reading one key table. The listing is a **tree**: chevrons and
  indent guides, folders opened in place with `Tab` (and kept open
  across a refresh), and **compact folders** -- a folder holding only a
  folder shares its row with it (`src/main/java`) and opens down to where
  the tree branches. Every file has an **icon** by the language the
  editor would open it as (the language files' extensions and filenames
  included), then by its name and extension. A **status column** at the
  right edge lines git's letters up (M, U, A, !), a folder with anything
  changed under it shows a dot, and ignored files -- and everything under
  an ignored folder -- are dimmed. Long names are cut in the middle so
  the extension still shows (`explorer_h…on.rs`); sizes and ages read
  "1.1 K" and "37 min". A **breadcrumb header** names the project and the
  folders down to where you are, then the project's kind, its branch and
  the counts; a key strip at the bottom shows the common keys, and `?`
  shows every one. The page lays out the rows that fit, so the header and
  the strip stay on screen however long the listing.

  **The sidebar follows the file being edited**: it opens on that file's
  project (else the workspace's, else where you started), and as you move
  between files it goes to each one's project, opens the folders down to
  it, selects it and tints its row -- without taking the keyboard.
  `SPC e r` shows the file there and focuses the sidebar; with
  `explorer.follow` off the sidebar stays where you put it (and `SPC e r`
  still works). Each project keeps its sidebar as it was left -- open or
  closed, its width, its open folders, its filter -- and gets it back
  when you return to it, in this session or the next.

  **It keeps up with the disk**: a file or folder made, removed or
  renamed by something else -- a terminal, an agent, a save as, a
  `git checkout` -- shows in the sidebar and the explorer pages as it
  happens, in the folders you have open, with your selection kept: the
  folders shown are watched, and a burst of changes is read once. Where
  the system sends no notice (a network share) the disk poll catches it
  within a couple of seconds, or as you come back to the window.
  `editor.watch_files = false` turns it off with the rest of the disk
  checks; a listing on another machine isn't looked at.

  **The mouse**: a click selects a row (and gives that listing the
  keyboard), a second click opens it, a click on a chevron opens or
  closes the folder, a breadcrumb segment goes to that folder, the wheel
  scrolls the rows without moving the selection, and the sidebar's edge
  drags to resize it (`explorer.width`).

  **`/` filters the whole tree** as you type: what's already listed
  narrows at once, and a search of the project's file list, off the UI
  thread, adds what's further down with the folders on the way opened.
  Matches are underlined; `Enter` keeps the filter, `Esc` clears it, and
  `n`/`N` step through the matches. `F` is still the fuzzy picker over
  everything under the folder.

  **`p` previews** the selected row in a pane beside the listing, and
  follows the selection: a file's first lines, numbered and highlighted;
  a picture; a Mermaid diagram (when the diagrams extension is
  installed); a folder's counts and contents. `P` opens the file in the
  editor's preview tab beside the listing, and `J`/`K` scroll the
  preview.

  **Names are typed in place**: `a`/`A` open a row for a new file or
  folder where it will go (a `/` in the name makes the folders on the
  way), and `R` turns the selected row's name into a field with the part
  before its extension selected. `c` and `+` still make a file and a
  folder. `explorer.hide` keeps names out of every listing by glob
  (`*.pyc`, `node_modules`).

  `SPC e d` arranges the classic two-listings-side-by-side layout out of
  the window system rather than as a panel of its own, so both halves
  are ordinary buffers that split, close and switch like any other --
  and `C`/`M` seed their destination with the directory the other half
  is showing, which is the whole reason to arrange two listings.

  Reading a directory happens **off the main thread**, for all three
  forms of the listing -- the pane, the sidebar and the directory
  picker. A slow path --
  a network share, a disk waking up -- leaves the editor completely
  usable, and the pane keeps showing where you are until the new listing
  arrives; after a moment the header names what it is waiting on and
  `Esc` stops waiting and leaves you where you were. (Nothing tries to
  cancel the read itself: a blocked `read_dir` on a share that has gone
  away sits in the kernel until SMB gives up, minutes later, and no
  amount of asking shortens that. Its result simply arrives stale and is
  dropped.) Git badges follow as a separate pass, so they never hold up
  the listing, and are skipped for `\\server\share` paths where running
  `git status` across the wire would cost more than it is worth.

  **Getting somewhere** does not mean walking there. `SPC e p` is a path
  bar: type it, with `Tab` completing a directory at a time, `~` and
  `%APPDATA%` expanded, quotes stripped off anything pasted out of
  Explorer, and forward slashes accepted. Typing a *file* opens it
  rather than refusing. Typing `\server` with no share asks the server
  what it has and offers the answer as a list -- off the main thread,
  because a host that is not there takes tens of seconds to say so.
  `SPC e b` is everywhere else worth going in one list: bookmarks first,
  then the machine's drives with free space (a mapped drive shows the
  share it really points at, since `Z:` on its own tells you nothing),
  then the directories you have actually been to, then registered
  projects. `SPC e m` bookmarks where you are, named after the folder,
  with no prompt -- a bookmark you can add without stopping to think is
  one you will actually add. Bookmarks are kept with the rest of what
  Fenix remembers about this machine, in `state\bookmarks.json`.

  **Renaming in bulk** is the thing an editor can do that a file manager
  cannot. `SPC e w` opens the listing's names as text, one per line, in
  place of the listing, so `:%s/`, visual block, macros and counts become
  bulk-rename tools nobody had to build; `SPC e W` works out what the
  edit asks for and shows a real example before doing any of it. A name
  may contain `/`, so it reorganises as well as renames. Line position
  is identity -- line N is entry N -- which is why adding or removing a
  line is refused rather than guessed at: a deleted line is not a
  deleted file. Two names given the same value, or a name landing on an
  untouched file, are refused up front, so a rejected edit changes
  nothing and stays on screen to fix. Swapping two names works, because
  when a rename set has a cycle in it everything is moved aside first
  and then into place -- and if any part of that fails, all of it is put
  back, since a bulk rename is one edit and half of one is a directory
  nobody asked for.

  **Copying and moving run in the background**, with a live count of
  files and bytes in the modeline and `SPC e k` to stop. Cancelling
  stops between files -- a file already being written has to finish,
  since there is no way to abandon a copy part way through without
  leaving a truncated one behind -- and what has already been copied
  stays, because that is what actually happened. `z` packs the marked
  set into a `.zip` (or `.tar.gz`, by extension) and `x` unpacks the
  archive at point into a folder of its own; both go through the
  `bsdtar` Windows ships, named by absolute path, because the `tar` on
  `PATH` is often GNU tar and GNU tar answers a request for a `.zip`
  with an uncompressed tar under that name. `i` shows what a column
  cannot hold -- every timestamp, the attributes, where a link points --
  and on a folder counts what is inside it, which is the one number a
  listing cannot show without walking the whole tree. `w` flips
  read-only, the attribute that stops an ordinary save.

  **The last mile** is the set of things that make trusting all of this
  easy. `SPC e o` opens the entry with whatever the system associates
  with it, because the answer to a `.xlsx` is Excel and not a hex dump.
  `SPC e O` shows it in Explorer, selected -- being unable to leave is
  not the same as not needing to. `SPC e y` copies the full path (the
  path, not the name: a path is what you paste into a terminal or
  another program's open dialog). `SPC e T` opens a shell *here*, which
  is what the pane-terminal work made possible -- without a working
  directory the first thing anybody types is a `cd`. `SPC e g` searches
  this directory once, leaving the next unqualified search meaning the
  project again, and `SPC e G` opens the Git page of the repository
  this folder is in, leaving the project where it was (open the folder
  as a project, `SPC p p`, to move everything there).

  Links and junctions are shown as links (`name →`) and coloured
  differently from real directories, because following one into a tree
  you did not expect to be in is exactly the surprise worth preventing;
  `i` says where one points.

  Deleting means the **Recycle Bin**, so a mistake is recoverable
  through Windows' own restore. Copying or moving onto something that
  already exists asks first, in a small menu beside the row --
  overwrite, skip, or keep both -- rather than silently destroying it, and skipping a *move* leaves the source
  where it was.
  `SPC f e` starts that same fuller explorer at your home directory
  instead of the current file's -- for a file that isn't in any project
  and isn't worth typing an absolute path for (something in
  `~/Downloads`, say): navigate down with the usual `j k l h`/`Enter`
  and open it directly, or press `S` once you're close to fuzzy-search
  every file under wherever you've navigated to, recursively (the same
  candidate list `SPC p f` builds, just rooted there instead of the
  project).
- **Files menu** (`SPC f ...`): `SPC f f` opens a file by typing its
  path (`~` expands to home, a relative path resolves against the
  project root) -- unlike every fuzzy finder here, it doesn't enumerate
  anything, so a `.gitignore`'d file (`.env`, say) opens exactly like
  any other, and a path that doesn't exist yet opens an empty buffer to
  save later. `SPC f a` is `SPC p f`'s fuzzy-find sibling but *including*
  gitignored files, for when you want to search by name rather than type
  the exact path. `SPC f r` fuzzy-finds a recently-opened file. `SPC f
  R`/`SPC f D`/`SPC f y` rename/delete (with confirmation)/copy-the-path
  of the file currently open.
- **Project tooling**: fuzzy find-file (`SPC p f`), project-wide search on
  the Search page (`SPC /`, `SPC p s`, below), whose matches are the
  quickfix list -- `SPC p n`/`SPC p N` step to the next/previous match
  directly in the editor, lighting the page's row, clamping (not
  wrapping) at either end.
- **Project hub** (`SPC p p`): every known project with its kind tag,
  branch, uncommitted changes and a health dot, pinned ones first, then
  by group. Typing filters (a folder path typed in adds it), `Tab`
  filters by kind (the extensions' kinds included), and the right column previews the selected project's
  health, git state, linked Jira work and tasks. `Enter` opens it, `P`
  pins, `g` sets its group, `d d` removes it from the list (the folder
  is untouched), `c` creates a new one, `h` and `,` open its doctor and
  settings. Opening a project gives it a workspace of its own and
  returns there next time -- `[windows] workspace_per_project = false`
  turns that off. In a project's workspace, a file of a project nested in
  it -- a crate of a Cargo workspace, a package of a monorepo -- is in the
  project you opened: its search, tasks, Git and extensions are that
  project's. Open the nested one as a project of its own to work in it
  alone. `SPC p P` is the old path-only quick switcher.
- **New projects** (`SPC p c`, or Home's *new project* row): a four-step
  wizard -- template, location (typed, or `b` to pick the folder in the
  explorer), the template's own questions, then a review of every file it
  will write and every command it will run (literal arguments, no shell)
  before anything touches the disk. Built-in templates:
  - *Python* (uv): an app or library; data processing (pandas or polars,
    matplotlib or plotly, optional notebooks); a desktop GUI (PySide6 or
    tkinter); a command-line tool (typer, click or argparse); a FastAPI
    web API (optional Dockerfile).
  - *Systems*: a Rust crate (binary -- optionally a clap CLI -- or
    library); a Cargo workspace; a C or C++ CMake project -- executable,
    static or shared library -- with presets, `.clangd` and GoogleTest,
    Catch2 or plain CTest.
  - *Web*: a Vite app (React, Vue, Svelte, Preact, Solid, Lit or vanilla,
    all TypeScript).
  - *Embedded*: an Arduino sketch, or an Arduino library with an example.
  - *Mission*: an SCOS-2000 MIB -- only the chosen `.dat` tables,
    listed as the project's MIB in its settings.
  - *Scripting*: a Tcl package with a tcltest suite.
  - *Start from*: a monorepo (optionally a Cargo, uv and/or npm
    workspace at its root) or an empty folder.

  Each writes a `.fenix/tools.json` with its build/run/test tasks, and
  offers `git init` with a first commit -- off by default when the
  location is already inside a repository. A template is a folder --
  `template.toml` plus a `files/` tree -- so your own go in
  `<config dir>/fenix/templates/`, and a repository can offer its own in
  `.fenix/templates/`. Files can hold `{{#if key}}`/`{{else}}`/`{{/if}}`
  line blocks; a `when` (on a file, a command, a task or a question) is
  `key`, `!key`, `key == value`, `key != value` or a list of them that
  must all hold; `after = true` writes a file once the commands have run
  (for scaffolders like `npm create` that want an empty folder). A failed
  step stops the run and keeps what's done: `r` retries it, `s` skips
  it, `o` opens what's there.
  `:project-new [template] [name] [key=value ...]` skips the pages --
  `:project-new python-uv orbit python=3.13 dev=pytest,ruff` lands on the
  review.
- **Monorepos and nested projects**: a project inside another
  repository is its own project -- its git summary and the doctor are
  scoped to its folder ("part of the X repository"). Tasks and the
  modeline use the project; the language server starts at the enclosing
  Cargo/uv/npm/pnpm/Go workspace, so navigation crosses crates. The hub
  lists a project's subprojects (up to four levels down, skipping build
  and dependency folders) indented beneath it, and opening one doesn't
  add it to the list. A project created inside a Cargo or uv workspace
  joins it. A folder of MIB tables isn't a project of its own: it's part
  of the project around it, and in no project when nothing around it
  is one.
- **Project doctor** (`SPC p h`): every check the project's kind needs --
  uv and whether the venv matches `uv.lock`, the language server (found
  even when installed off PATH), debugpy; `arduino-cli`, the board's
  core and whether its port is connected; a MIB's tables, over-long rows
  and references that point nowhere -- each with its fix. `f` runs the fix
  under the cursor, `F` every fix that's safe to run unasked (syncing a
  venv, `git init`; never an install), `Enter` opens a check's file, `y`
  copies a report.
- **Project settings** (`SPC p ,`): `.fenix/tools.json` as rows -- tasks,
  language servers, the debug launch and its environment -- plus the
  project's kind, group, pin and Jira key. Commands are typed as one line
  (quotes group, backslashes stay literal); every edit is validated
  before it's written, `t` runs a task, `e` opens the raw JSON.
- **Project identity**: every project has a kind (Python, Arduino, Rust,
  Tcl, ...), detected from its files or declared as `[project]
  kind = "..."` in `.fenix/settings.toml`. Language packs add kinds of
  their own (`[[contributes.project_kinds]]`) for what Fenix doesn't
  recognise: with the Java pack installed a Maven project is `JAVA`
  rather than `DIR`, and kinds come and go as packs are installed,
  switched off or removed, without a restart. A pack never changes the
  kind of a project Fenix recognises itself. Its tag, one to four
  characters, leads the modeline (`PY orbit-tools · decoder.py`) and
  Home's project rows (with the doctor's health dot), and the window is
  titled after the project. A declared kind no installed extension knows
  (`kind = "java"` without the Java pack) is kept as written, and the
  project is what its files make it until the pack is installed.
- **Files changing on disk**: every open file is checked against what's
  actually on disk a couple of times a second, and whenever the window
  regains focus. Both are needed -- focus catches editing in another
  application, and the timer catches Fenix's *own* terminal panel, which
  never takes focus away from the window at all. A clean buffer is
  re-read in place, keeping every pane on the line it was on. A buffer
  with unsaved edits is never touched: it's flagged instead, shown as
  `[disk]` in the modeline, and `:w` on it **refuses** rather than
  overwriting -- `:w!` keeps yours, `:e!` takes theirs. That refusal is
  the point of the whole feature. A plain write is a whole-file
  overwrite, so without it, running `git checkout` or a formatter in the
  terminal two splits away and then pressing `:w` silently discards it,
  with nothing to recover from.

  A deleted file never blanks its buffer -- a "safe write" in another
  editor removes and recreates the file, and an editor that empties your
  buffer for that moment is worse than one that says nothing. A file
  rewritten with identical content (a build, a formatter that changed
  nothing) says nothing either. The periodic check is a `stat` per open
  file, comparing modification time and length; the save guard reads the
  file outright, because that check can miss a same-length edit made
  inside the filesystem's timestamp granularity and a write is the one
  moment where being approximately right costs somebody their work.
  `[editor] watch_files = false` turns the whole thing off, for a
  working copy on a network share.
- **Auto-save**, off unless you turn it on (`editor.auto_save` on the
  Settings page): `after_delay` saves a file once its edits have rested
  `editor.auto_save_delay_ms` (a second), `on_focus_change` when you
  leave it for another buffer, pane or application. It saves the same
  way `:w` does, with the same check first, so a file that changed on
  disk since it was read is never written over -- the conflict is yours
  to settle, and auto-save leaves that file alone until you have (`:w!`
  or `:e!`), as it does one whose save failed. A buffer with no file
  yet, a file that wasn't on disk when you opened it (its first save is
  yours), one shown read-only and a remote project's file are left alone, and auto-saving doesn't run
  `editor.format_on_save`'s formatter: text moving while you type is
  worse than a file left unformatted until you save it yourself.
- **Safe saves**: documents, settings, and recovery snapshots are staged beside
  their destination, explicitly flushed and synced, then replaced. Windows
  replacement preserves destination ACLs and refuses sharing violations; failed
  saves leave buffers dirty. `:w <path>` names and saves an unnamed buffer
  without overwriting an existing file (spaces in the path are preserved).
- **Crash recovery**: every editable buffer with unsaved changes, including unnamed scratch work, is written to a
  snapshot a couple of times a second, so a crash, a power cut or a
  killed process costs at most a moment's typing instead of everything
  since the last `:w`. The snapshot is deleted the instant the buffer is
  saved or deliberately closed, so a normal session leaves nothing
  behind and only an abnormal exit leaves anything to find. On the next
  start, if anything survived, the modeline says which files and that
  `SPC f v` recovers them; recovering loads the text back as an
  *unsaved* edit, so `:w` accepts it and `:e!` throws it away -- the
  same pair of answers as any other two versions that disagree.
  Recovery continues when file watching is disabled. A failed snapshot displays
  `[recovery failed]` until recovery succeeds or the affected work is saved or
  discarded. Unnamed snapshots recover into unnamed, unsaved buffers.
  Snapshots older than two weeks are cleaned up on startup.

  Deliberately **not** Vim's swap files. Those live next to the file
  being edited, which means `.gitignore` entries and build tools
  tripping over them, and they carry a locking protocol for "another
  instance has this file open" that Fenix has no use for -- their
  famous failure mode, a stale `.swp` prompting about a file nobody is
  editing, is worse than the loss they prevent. Snapshots here live in
  one directory under Fenix's own config location, keyed by a hash of
  the file's path, and never touch the working tree. Nor is there a
  modal "recover?" prompt on launch: it says what's there and gets out
  of the way.
- **The Search page** (`SPC /`, `SPC p s`; `SPC s s` for this file or
  the Visual selection; `SPC s p` and `SPC s r` with Replace open): a
  page beside the file you're in that searches as you type, off the UI
  thread, and streams in what it finds, grouped by file -- each match with its line
  number, lit. A match the selection rests on for a second opens beside the
  page, so going down the list doesn't open every file on the way. It's
  ripgrep's own libraries in-process (no `rg` needed),
  honouring `.gitignore`; a new keystroke cancels the search before it,
  and one that finds too much stops at `search.max_results` and says so.
  - **Toggles** on the field: `Alt-c` match case (off: smart-case),
    `Alt-w` whole word, `Alt-r` regex -- literal by default, so
    `foo.bar(` finds `foo.bar(`; a bad regex says why under the field
    and the last results stay. `Alt-h` hidden and ignored files too.
  - **Scope** (`Alt-s`): the project, the folder it came from (`SPC e g`
    in the explorer), every open file (unsaved text included), this file,
    the selection, or the files Git says changed. `f` edits the file
    globs (`*.rs !target`; `search.exclude` sets the defaults); `+`/`-`
    show lines of context around each match.
  - **Results**: `j`/`k` walk the matches (the selection is shown in the
    pane beside, as the preview tab; `p` stops or starts that), `Enter`
    goes to one, `Tab`/`za` fold a file, `zM`/`zR` all of them. The page
    stays as a tab; `SPC s .` brings the last search back after it's
    closed, and `↑`/`↓` in the field walk each project's history.
  - **Replace** (`r`): every match shows what it becomes, the old text
    then the new, `$1`/`\1` groups and, with `Alt-p`, the match's case
    kept (`Helper` -> `Assist`). `x` leaves out a match's line, `X` its
    file; `R` replaces what's left after a yes. A file changed since the
    search is left alone and searched again; open files change in their
    buffers (unsaved), the rest on the disk. `SPC s u` (or
    `:undo-refactor`) puts every file back that hasn't been edited since.
  - `SPC s *` searches the project for the word under the cursor, as a
    whole word. `SPC s l` fuzzy-finds a line in the buffer -- and `SPC s s`
    does on a buffer that isn't a file, which the page can't search.
- **One Fenix, opened from anywhere**: `fenix file`, Explorer's "Open
  With" or a double-click hands the file to the Fenix already running,
  which comes to the front (un-minimized). `fenix src/main.rs:12:3`
  opens at a line and column -- a drive letter is part of the path --
  `--goto` always reads a position, and `--project <dir>` switches to a
  project as `SPC p p` does. The hand-off goes over a channel only you
  can reach (a named pipe per user and login session on Windows, a
  Unix socket in a private folder on Linux), so on a shared machine
  your files never open in someone else's editor. Other tools can
  script it -- open files at a position, open a project, ask what's in
  focus, list Fenix's commands with their keys and run the ones that
  make sense from outside (the agenda, switching project...), capture a
  line into the notebook, list agenda tasks and clock in or out -- with
  the JSON-RPC protocol in [CONTROL.md](CONTROL.md).

## Windows and the UI

- **Panels.** The window is a tray, and everything in it sits on it as a
  rounded panel a small gap from the next: each pane, the sidebar, the
  terminal, the agents' dock and the debug drawer. There are no lines
  between them; dragging in the gap between two panes resizes the split.
  The panel that has the keyboard -- a pane, the sidebar, the terminal,
  the debug drawer -- has a quiet edge in the mode's colour, once there's
  more than one to tell apart. `appearance.panels = "flat"` draws them as
  before 1.4 instead: edge to edge, lines between them, no tray.
  Inside a panel, what belongs together is a card -- an agent's tool
  calls, a debugger column -- and keys are shown on caps. The tray, the
  cards and the inputs are the theme's (`[surfaces]`'s `tray`, `card` and
  `input`), worked out from its colours when it doesn't set them.
  A page's tab has its icon and plain name -- Settings, Search · HEADER,
  Git · orbit-ground -- and the page starts right under it. Pages draw
  their fields as input boxes, their options as toggles, what's on or off
  as switches and their sections as cards: Settings, Git status, Search and
  the Git log.

- **Notifications**, in the manner of Dunst: toasts stacked in a corner
  of the window (`notifications.position`), newest nearest it, for what
  finished or wants you -- an agent's turn or its question, a task that
  took a while or failed, an extension's news. Each has a source, a
  summary, a body, an urgency (low, normal, critical: the rail down its
  left edge) and actions: `SPC o .` or a click does the first, another
  button dismisses it, `SPC o x` dismisses the newest and `SPC o X` all.
  They time out by urgency -- a critical one stays -- counted only while
  Fenix is in front, so one that came while you were away is still there
  when you're back. One with the same tag replaces the one showing (a
  progress bar that moves on); the same again stacks, counted (×3). Past
  `notifications.max_visible` they wait their turn. **The history**
  (`SPC o n`) keeps the last 200: act on one again, show it again,
  forget it, filter them. **Do not disturb** (`SPC t q`) keeps all but
  the critical ones to the history and says on the modeline how many
  came. **Rules** per source (`notifications.rules`) mute one, keep it to
  the history, or show it at another urgency. While Fenix isn't in
  front, each also goes to the system's own notifications (`notify-send`
  on Linux, a Windows toast, macOS's), as `notifications.system` says.
  `notifications.test` shows one of each. Extensions notify with
  `notify-with` (API 1.3).
- **Copying from pages**: drag over any page's text -- the Git pages,
  Search, a task's output, the tests, an agent's thread, an extension's
  page -- to select it; `y` or `Ctrl+C` copies it, `Esc` lets go, and any
  other key lets go and goes to the page. A listing and an extension's
  page that takes the mouse keep their own clicks.
- **The mouse**, for when the hand is on it anyway -- every keyboard way
  stays. A click in a file puts the cursor on the glyph clicked (through
  the gutter, folds, tabs, an extension's inlays, the sticky headers and
  sideways scroll; past a line's end is its end, under the last line is
  the last line); Insert stays Insert, Visual ends. Dragging selects
  (Visual), and past the pane's top or bottom keeps scrolling; a double
  click selects a word (by the word characters `w` uses), a triple click
  the line, and dragging on from either goes a word or a line at a time.
  Shift-click stretches the selection from the cursor, and Alt-drag
  selects a block. A click goes on the jumplist only when it moves the
  cursor ten lines or more, so `Ctrl-O` comes back from a far one but
  isn't filled by every little one. The border between two splits
  drags to resize them (the pointer shows which way); a tab drags along
  its strip, onto another pane to move there, or onto a pane's edge to
  split it with the tab in the new half; a middle click closes a tab. A
  right click in the text opens a menu where the pointer is -- go to
  definition, references, rename, code actions, hover, cut, copy, paste,
  select all, the fold, a breakpoint, ask the agent -- each with its key
  beside it; on a tab, close it, the others or those to its right, split
  with it, copy its path or reveal it. j/k or the arrows and Enter work
  it too; a click outside or Esc closes it. Resting the pointer on a
  symbol for `editor.hover_delay_ms` shows what `K` would, under it,
  with any problem there first; moving off or typing closes it
  (`editor.mouse_hover` turns it off). Pages, listings, terminals and
  extensions' surfaces keep their own mouse.
- **Windows, buffers, workspaces**: splits (`SPC w v`/`SPC w s`) with each
  pane keeping its own independent cursor and scroll position, directional
  navigation, a buffer switcher (`SPC b b`), and Doom-Emacs-style
  workspaces (`SPC TAB`) -- a new one (`SPC TAB n`) starts on a Home of
  its own; name one (`SPC TAB r`), jump straight to it
  by name instead of only cycling (`SPC TAB TAB`), or define a shelf of
  them in `SPC ,` (Workspaces) and open-or-switch-to one on
  demand (`SPC TAB f`). Every pane shows a small title bar naming its
  buffer (the filename, or a placeholder like `*dashboard*`/`*docker*`/
  a dired buffer's own directory for one with no path) -- with a split
  open, two different files are labeled at a glance, not just whichever
  one happens to be focused (the modeline only ever names that one).
  One editor can also drive several OS windows at once (`SPC w n`) --
  one per monitor, say. They are one process sharing one buffer list, one
  undo history and the same extensions, so the same file can be open in both
  and edits show up in each; only the split layout is per window.
  Inside the `SPC w` group, lowercase acts on a split and uppercase on the
  whole OS window. `fenix --new-window <file>` adds one from a shortcut or
  the shell instead of handing the file to the window already open.
  Directional pane navigation ignores the boundary between them: walking
  off the left edge of the window on one monitor continues into the window
  on the monitor beside it, landing on whichever of its panes is actually
  adjacent (its rightmost, coming from that side -- not its first). It is
  one rule over one list of rectangles in desktop coordinates, so panes in
  the current window win simply by being nearer, and an open sidebar is
  reached before the next monitor for the same reason.
  The windows share one font database and one glyph atlas, so opening a
  second one doesn't re-scan your system fonts, and each scales text by
  its own monitor's DPI factor -- `font_size` is a logical size, so the
  same setting looks the same on a 100% screen and a 150% one.
  The focused pane's title is colored with an accent so it's obvious at
  a glance which one has focus, whether you're editing, or inside the
  Docker or Git panel. On the Docker and Git panels specifically, every
  title is also prefixed with a number (`1. Containers`, `2. Images`,
  ...) -- pressing that digit jumps focus straight to the matching pane.
- **Modeline**: mode badge, filename, and cursor position on the left;
  a live local date/time clock flush against the right edge, ticking in
  place as you work (omitted rather than overlapping anything if the
  window's too narrow to fit it).
- **Home** (the start-up dashboard; `gh` or `SPC o d` to go back to it):
  every workspace has one, pinned as the first tab of every pane under
  the workspace's name, and it never closes. A workspace opened from the
  project hub gets a Home of that project -- its recent files and TODOs
  only, with the project's name next to the date. The Fenix logo and
  the date, a find field (`SPC SPC`), then three columns --
  the file to resume and recent files; known projects with their git
  branch; today's agenda tasks (the one on the clock first, with its
  running time) and the project's TODO comments -- over a recovery
  notice and a key strip. `j`/`k` move within a column, `h`/`l` across,
  `Enter` opens, `1`-`9` open a numbered project or file directly. The
  columns reflow to two, then one, as the window narrows, and every
  colour comes from the active theme (the brand orange only marks a
  running timer). With `updates.check` on (it's off unless you turn it on),
  a quiet line under the date says when a newer Fenix is out -- looked
  for once a day; `app.check_for_updates` looks when asked. With
  `updates.channel = "nightly"`, a newer nightly counts too; a nightly
  build says on that line which one it is. Nothing is
  downloaded (see CONFIGURATION.md's Looking for a newer Fenix).
- **Welcome** (`SPC h w`, and a fresh install's first screen): five
  steps, one at a time -- what Fenix is; how you'd like to edit (Vim keys,
  recommended, or standard keys); a theme and the text size, applied as
  you pick them; the extension packs (`x` opens them to install); and
  where to learn: the tutorial, the keys page, a folder to work in. Each
  choice is a setting in use at once. `Enter` and `←` step through, `Esc`
  skips the rest, and a click on a key's cap -- or on a choice -- presses
  it. Finishing writes `settings.toml`, so the next start goes to Home.
- **Tutorial** (`SPC h T`, and `t` on the welcome at first launch):
  vimtutor for all of Fenix, in sections of lessons. Editing: modes
  and moving; words, lines and counts; operators and text objects; Visual
  mode; search and substitute; registers and macros. Fenix: the `SPC`
  leader and which-key; finding files and searching; windows and splits;
  pages (Git, projects, tasks); terminals; settings and extensions. Git:
  stage, commit, log -- in a repository made fresh for the lesson, never
  yours. An extension adds its own section: the Review extension's Pull
  requests (the reviews, a pull request written and kept as a draft). A
  lesson opens a practice buffer beside the page and gives its task a
  step at a time; a step is checked by what came of it -- the buffer's
  text, the cursor, the windows, the page or picker in front -- not by the
  keys, so any way there passes. A hint shows after a try that didn't do
  it, or a pause; `s` skips a step (Git's, outside a repository), `r`
  starts the lesson again. The lessons done are kept between runs
  (`state/tutorial.json`), and once they all are it says where the rest
  is: `d` opens [KEYBINDINGS.md](KEYBINDINGS.md). Lessons are data (`tutorial/*.toml`), so an
  extension's `tutorial/` folder adds its own -- a language pack's, say.
  A step can wait for an extension's page (`page = "fenix.review/reviews"`)
  or for what's true of the Git page (`git/staged`, `git/clean`,
  `git/menu/commit`), and a lesson's `[repo]` gives it a practice
  repository.
- **Icon and logo**: drawn from one vector definition in `fenix-brand`
  (the "Forged F" mark and the Martian Mono wordmark, kept as outlines
  so no font ships). The build script generates the `.ico` embedded in
  every Windows `fenix.exe`, the window/taskbar icon is rendered from
  the same geometry at runtime, and the committed `fenix.ico` and
  `docs/brand/*.png` are regenerated with `cargo run -p fenix-brand
  --example write-icon` -- a test fails if they drift.
- **Accessibility.**
  - *Text that comes without a key.* Dictation, the on-screen
    keyboard, password managers' auto-type and automation tools often
    send text as characters rather than key presses (on Windows,
    `SendInput` with `KEYEVENTF_UNICODE`); it's typed wherever typing
    goes -- a buffer in Insert, a prompt, a picker, a terminal -- and in
    Normal it's keys like any other. Text an input method commits is
    typed the same way.
  - *Right-to-left text.* A line in Hebrew or Arabic, or mixing them
    with left-to-right text, is laid out left to right from the gutter,
    as every line is, with its right-to-left runs reordered and shaped
    so they read correctly; its line number stays. The caret, the
    selection, search matches and a click go by the characters as
    drawn: a block caret is on the letter it's on, a bar in Insert at
    the edge you'd type at. Motions, edits and column numbers still go
    by the text's own (logical) order, and a whole right-to-left
    paragraph isn't right-aligned: Fenix has no right-to-left mode.
  - *Screen readers.* Fenix tells a screen reader (Narrator, NVDA,
    JAWS, Orca, VoiceOver) about the text you're in: its lines around
    the cursor, the cursor and the selection, so moving reads the line,
    word or character you land on; a prompt (`:`, `/`, a rename) as you
    type in it; the modeline; and each change of mode and each message
    as it comes, errors at once. Nothing is worked out until a screen
    reader asks. Pickers, which-key, the terminal and the other panes
    come next -- see [the plan](plans/screen-reader.md).
    `accessibility.screen_reader` (on) turns it off, from the next start.

## Containers

Containers are an extension now, `fenix.containers` in the registry (`SPC h
x`, or the welcome's Lab pack): Docker, Podman and wslc, stacks and the
project's `compose.yaml`, live logs merged across a stack, performance,
images and their layers, volumes and networks. `SPC d d` opens it. Its
README has its keys.

## Git, GitHub and GitLab

- **Git status page** (`SPC g g`): one page for the repository the
  focused file is in. The header says where the branch stands -- its
  upstream (ahead/behind, when it was last fetched, or "not pushed yet")
  and its base branch (`[git] base_branch`, else `main`/`master`,
  preferring `origin`'s copy) -- and a suspended rebase or merge leads
  the page with its keys. Below: Conflicted, Untracked, Unstaged,
  Staged, Stashes, Unpulled, Unpushed and Recent commits, each folding
  with `Tab`. `Tab` on a file opens its diff inline, under its name;
  `s`/`S` stage and unstage a file, a hunk, or -- with `V` over some
  diff lines -- just those lines, and `d` discards (asking first; an
  untracked file is named as deleted). `Tab` on a new file shows what's
  in it, on a new folder which files, and on a stash its files -- and
  on one of those, its diff -- so a stash is looked at before it's
  applied. `i` on a new file ignores it: in `.gitignore`, every file of
  its kind (`*.log`), or just in this clone (`info/exclude`). A Tags
  section lists the newest tags; `.` on one pushes or deletes it. `Enter` opens the file at the
  line. Every verb with more than one form is a menu that opens under
  the row you're on: `c` commit (commit, amend, extend, reword, fixup,
  fixup-and-squash; flags `-a` all tracked, `-s` sign-off, `-n` skip
  hooks), `P` push (a new branch's first push sets its upstream; a push
  that would replace commits on the remote shows exactly which, and
  offers `--force-with-lease`), `p` pull (rebase, merge, fetch), `b`
  branch (switch, create, rename, merge in, rebase onto, delete branches
  whose upstream is gone, and spin off -- the commits not pushed yet
  onto a new branch, this one back to its upstream: for "I committed on
  main"), `z` stash (everything, with untracked, staged
  only, this file), `l` log, `r` rebase (continue/skip/abort while one
  is suspended). `Enter` on a commit is its own menu: fix it up with
  what's staged (folded in at once by an autosquash rebase), reword,
  revert, branch or tag there, reset to it, or bisect from it (good
  there, bad at HEAD; while it runs, `r g`/`r b`/`r s` mark each commit
  git checks out and say how many steps are left, then name the first
  bad one, and `r a` ends it). Operations run off the UI
  thread, one at a time, in the order you ask for them (a file staged
  moves to Staged as you press `s`, before git has run); the page says
  what's running, how many wait, and how each ended,
  and `$` shows the full output. It refreshes itself every couple of
  seconds while it's visible.
  **Every operation is logged, and `U` takes the last one back** --
  after showing what it will do ("feature goes back to d42f6e1 ... brings
  back 3 commits and the uncommitted changes saved before it"). Before
  anything that throws work away runs (a discard, a hard reset, a
  dropped stash), Fenix saves that work as git objects first, so it
  can come back. Undoing a commit leaves its changes staged; undoing an
  undo redoes it. The log lives in the repository's own git dir
  (`.git/fenix/oplog`, never committed); `SPC g z` opens the page on
  its Operations section, where `U` on any entry undoes that one. A
  push can't be taken back, and says so.
- **Git in the file you're editing**: `]h`/`[h` move between the
  changed hunks the gutter marks, `SPC g a` stages the one under the
  cursor, `SPC g d` discards it (asking first; `U` brings it back), and
  `SPC g i` shows it in a popup. `SPC g B` puts blame beside the text --
  commit, author and age on the first line of each run from one commit,
  coloured by how recent the change is -- read from the buffer as it
  stands, so unsaved lines read "not committed yet" and it follows your
  edits; `SPC g e` shows the full commit behind the cursor's line.
  `SPC g w` switches branch, the one you left most recently first (from
  the reflog), with ahead/behind and age; a remote-only branch becomes a
  local one tracking it. When local changes are in the way it offers to
  stash them, and they come back when you switch back to that branch.
  The modeline carries the focused file's branch, how far it is ahead
  and behind its upstream, and how many files have changes
  (`feature/x ↑2 •3`) -- and while a rebase or merge is stopped, says so
  loudly, with its keys, in every window. `[git] auto_fetch = 5m` fetches
  in the background when the last fetch is older than that, so those
  numbers are true.
- **Git log** (`SPC g l`): history that acts. The current branch, or
  every branch as a graph (`a`); `SPC g h` is the focused file's history
  (following renames) and `SPC g H` the history of the lines last
  selected in Visual mode (`git log -L`), each commit with the patch that
  changed them. `Tab` opens a commit to its files and a file to its diff,
  inline; `/` filters by words in the message or `author:name`. `Enter`
  on a commit is its menu -- fix it up with what's staged, reword the
  last one, revert, cherry-pick one from another branch, check it out,
  branch or tag there, reset to it -- each logged, so `U` on the Git
  page takes it back. The graph view with its refs tree is `SPC g G`.
- **Interactive rebase** (`r i` on the Git page, from the upstream or
  base; `i` on a commit in the Log page, from that commit): the commits
  it would replay, newest first, with one key per verb -- `p` pick, `r`
  reword (the message is written in the compose buffer), `e` edit, `s`
  squash, `f` fixup, `d` drop -- and `J`/`K` to move one. `fixup!` and
  `squash!` commits start out next to the commit they name. Below the
  list, the branch as it will be: which commits survive, what folds into
  them, what's dropped, and a warning when some are already pushed.
  Nothing runs until `C-c C-c`; Fenix writes the todo list itself and
  git does the rest, and a stop for `edit` or a conflict hands over to
  the Git page's banner (`r c` / `r a`). The whole rebase is one entry
  in the operation log -- `U` takes it back.
- **Worktrees** (`w` on the Git page): `w a` checks a branch out --
  existing or new -- in a folder beside the repository
  (`fenix.hotfix` next to `fenix`) and opens it as a workspace of its
  own, so looking at another branch never means stashing your work.
  When there's more than one, the Git page lists them; `Enter` opens
  one, `w d` removes one (refused while it has uncommitted changes), `w
  p` forgets ones whose folder is gone. Switching to a branch that's
  checked out in another worktree opens that worktree instead of
  failing. `[git] layout = panes` keeps the older
  panel below.
- **Git panel** (Lazygit-style; `[git] layout = panes`): a seven-pane
  workspace -- Status/Staged/Unstaged/Branches/Commits/Stash stacked on
  the left (each its own real, Vim-navigable buffer with a title bar),
  Main on the right showing a diff of whatever's under the cursor in
  Staged/Unstaged/Commits/Stash. Main is a real diff *viewer*, not
  colored text: every row carries the file, hunk and old/new line
  numbers it came from, shown in two dim line-number columns beside the
  verbatim patch line. That's what makes hunk-level work possible --
  `s`/`S` stage/unstage just the hunk under the cursor (a patch built
  from that one hunk and piped through `git apply`, so the rest of the
  file stays exactly as it was), `d` discards it (with confirmation),
  `]`/`[` jump between hunks, `Tab` folds a file down to its header, and
  `Enter` opens the real file at the line under the cursor. Staged and Unstaged are two independent
  views of the same file list (a file that's both staged *and* further
  modified appears in both, since git tracks the two halves separately)
  -- `s`/`S` stage/unstage the file under the cursor from either pane,
  `a`/`A` stage/unstage everything, `c` commits (opening a compose
  buffer for the message -- a subject, a blank line and a body, which is
  the convention and which a one-line prompt cannot express),
  `d` on Unstaged discards the file under the cursor (`y`/`n` confirm,
  handling untracked files correctly via `git clean` rather than `git
  checkout`), `z` stashes every change, `P`/`p` push/pull. Status is a
  fixed repo-overview summary (branch, upstream, ahead/behind, staged/
  unstaged/untracked counts) that live-updates on its own every ~2s via
  a background poller, independent of cursor movement -- the inverse of
  the Docker panel's Status/Logs split, same pattern, roles swapped to
  match what's actually true of each domain. A long Status value word-
  wraps onto indented continuation lines, same as the Docker panel's own
  Status pane. On Branches: `c` checks out
  the branch under the cursor, `n` creates a new one (prompts for a
  name), `d` deletes it (confirm). On Stash: `a` applies the entry under
  the cursor, `g` pops it, `d` drops it (confirm). `u` refreshes the
  whole session from any pane; `x` on Staged/Unstaged/Branches/Commits/
  Stash shows a contextual popup of that pane's keys, same dismiss-on-
  next-keypress convention as Docker's. Real lazygit's own `<space>`
  stage-toggle isn't used here -- `SPC` is already Fenix's global
  leader-key trigger -- so Staged/Unstaged use separate `s`/`S` keys
  instead, matching the Docker panel's own `s`/`S`/`R` precedent.
  Main's diff fetch runs off the input thread (a background thread posts
  the result back when it lands, discarding a slow one a faster later
  selection already superseded) so scrolling through many files never
  blocks the UI waiting on a `git` subprocess. `SPC g q` closes the
  whole session.
- **History / commit graph** (`SPC g G`): a real commit DAG across
  *every* branch (`git log --all`), drawn the way `git log --graph`
  draws it -- two columns per lane, with a connector row below a merge
  (`|\`) and above the commit that branches converge on (`|/`), so the
  shape of the history is legible instead of crammed onto one line per
  commit. Each row carries its short hash (padded to a common width, as
  git abbreviates hashes to differing lengths), the refs pointing at it
  (`(HEAD -> develop)`, `(origin/main)`, tags), and its subject; moving
  down the graph shows that commit's author, date, full message and
  diff in the shared diff viewer -- with its files folded when it
  touched more than one, so a wide-ranging commit reads as a scannable
  list of what it touched and `Tab` opens whichever file you want to
  look at. `1`/`2`/`3` jump straight to the Graph, Refs and Commit
  panes, and `x` lists the keys the focused pane understands. Rails are ASCII by default because the
  box-drawing alternatives are missing from many monospace fonts, and
  the fallback font's different character width knocks every row out of
  alignment -- `[git] graph_style = unicode` opts in if yours has them. Beside it, a refs tree of Local / Remotes / Tags,
  where every local branch is badged with how it stands against its
  upstream -- `[=]` in sync, `[^2]` ahead, `[v3]` behind, `[^2 v3]`
  diverged, `[gone]` when the remote branch was deleted, `[--]` when
  there's no upstream at all -- led by how long ago you last fetched,
  since every one of those badges is only as current as that. `SPC g f`
  fetches (`--all --prune`, so deleted remote branches actually
  disappear and `[gone]` becomes true); `u` refreshes; `SPC g q` closes.
- **Compare** (`SPC g c`): your branch against any other -- local,
  remote or a tag. The picker leads with the base branch from `SPC ,`
  (its `origin/` copy first, else `main`/`master`), so "how does this
  differ from the mainline" is two keys and an Enter. The page's header
  says where the two stand: the merge base, how far ahead and behind,
  how many files and lines, and -- for a remote ref -- how long ago you
  last fetched (`f` fetches just that remote). Under it, the commits
  each side has that the other doesn't, and every file that differs
  with its line counts and renames; `Tab` opens a file's diff inline or
  a commit to its files, `Enter` goes to the file at that line, `o`
  shows the target's version of it. Three-dot by default (what your side
  did since the two split -- what a pull request shows); `t` switches
  to two-dot, every difference between the trees. `w` brings in what
  isn't committed yet, untracked files included; `s` turns the
  comparison round, to see what the other branch has over yours; `R`
  picks a side other than HEAD. `D` on the new pull request page opens
  it on the request's base.
- **Side by side** (`SPC g v`, or `v` on a file in Compare): the file
  you're editing beside its version on any branch -- that version
  read-only on the left, your buffer on the right, still yours to edit.
  Blank rows keep the two lined up the way the merge view does: a block
  you added has space beside it, a block only the branch has leaves a
  gap on your side, so matching lines always sit on the same row. Added,
  removed and changed lines are tinted, changed words marked; the panes
  scroll together and the cursor's line is matched across. It follows
  your typing -- worked out in memory, nothing saved, no git per key.
  `]c`/`[c` walk the changes, `do` (Vim's diff obtain) takes the
  branch's version of the one under the cursor, as one undo step; `q`
  in the left pane or `SPC g q` closes it.
- **Rebase, merge and conflicts**: `SPC g r` rebases the current branch
  onto a ref you pick, `SPC g m` merges one in, `SPC g p` pulls with
  `--rebase`, and a push from the Git page's push menu with `-f` is
  always `--force-with-lease`, never a bare `--force`, so a rebase-and-push
  can't silently discard what someone else pushed in between. When one
  of those stops, the Status pane leads with a banner naming what's
  suspended and how far it got (`REBASING 3/7 -- SPC g x c continue,
  SPC g x a abort`), and lists the conflicted files as their own section;
  `SPC g x c` and `SPC g x a` finish or undo whichever operation it is --
  rebase, merge, cherry-pick or revert -- so there's one pair of keys to
  remember rather than one per operation. In a conflicted file, `SPC g x j`
  and `SPC g x k` walk the markers and `SPC g x o`/`t`/`b` keep
  ours, theirs, or both for the conflict under the cursor, markers
  removed. Anything that rewrites the working tree also re-reads the
  files you already have open, so a buffer never keeps showing what a
  file said before the rebase -- saving that stale text would have
  written it straight back over git's conflict markers. A file with
  unsaved edits is left alone and counted in a message instead: your own
  work always outranks the refresh.
- **Resolving conflicts** (`SPC g x x`): the conflicted files on the
  left, the selected one shown as **two aligned columns** on the right
  -- your side and the incoming side on the same row, with shared text
  spanning the full width so it still reads as one file. `o` keeps the
  left, `t` the right, `b` both, `n`/`p` walk the conflicts, `s` stages
  the file once nothing is left (and refuses while markers remain, so
  they can't be committed), and `u` puts the conflict back if a choice
  went the wrong way. On the file list, `o`/`t` take a whole file from
  one side and stage it in one step.

  The reason this is a view and not just the raw markers: **both
  columns are labelled with the branch they actually came from**.
  During a rebase git replays your commits onto the target, so at every
  step `HEAD` -- what git calls "ours" -- is the branch you're rebasing
  *onto*, and "theirs" is your own work. Reading `<<<<<<< HEAD` as "my
  version" and keeping it deletes the commit you were rebasing. So
  nothing here says "ours" or "theirs": the columns, the keys, the
  status banner and the message after each choice all name the branch
  (`kept develop`, `o = keep myfeature`) and spell out its role. Opening
  a conflicted file directly still works, and its markers are colored
  with the same two colors the columns use.
- **Pull requests, on GitHub and GitLab**, from the Review extension
  (`fenix.review`, the welcome's Review pack). Which forge a repository
  is on is read from its `origin` remote: `github.com` is GitHub,
  anything else the GitLab of `gitlab.base_url`. GitHub signs in through
  the GitHub CLI (`gh auth login`) when it's installed, else
  `github.token`; nothing is configured per repository. It's the forge
  for the Git page: its header says how the branch's request stands --
  draft, checks, who approved, how many threads are still open -- and
  `o` there reviews it, or opens a new one.
  - **Opening one** (`SPC g P`, or `o` on the Git page): a page
    prefilled from the branch -- the title from its one commit or its
    name as a sentence, the description from the project's template --
    GitLab's default description template (Settings > Merge requests),
    else the repository's own (`.gitlab/merge_request_templates/`, GitHub's
    `pull_request_template.md` or `.github/PULL_REQUEST_TEMPLATE/`; with
    several, `Default` first and `h`/`l` on Template to switch) or else a
    summary of its commits, the base from `git.base_branch`, you as the
    assignee, a Jira key in the branch name (`feature/FNX-58-...`) linked
    as `Refs FNX-58`, and the reviewers from `git.reviewers` (or the
    project's own `.fenix/settings.toml`).
    `Enter` edits a field in place, `e` writes the description in a
    compose pane (`A` there has the agent write it), `d` toggles draft. Under the form are the commits it
    brings and what's worth knowing first: whether it's pushed, whether
    it merges into the base without conflicts, how far the base moved,
    and `fixup!` commits not folded in yet. `S S` opens it -- pushing the
    branch first when it isn't, and never asking you to review your own.
  - **The reviews** (`SPC g M`, or `M` on the Git page): what's waiting
    on your review first, then yours and every open one (`Tab`), with a
    dot on the ones that moved since you last looked. `Enter` reviews
    one here, `w` in a worktree of its own beside the repository, so
    your own work stays where it is, and `c` checks one out as `mr-N`.
  - **The review page**: every changed file, with the ones you've
    marked viewed folded away until they change again, and the review
    threads under the lines they hang on. Comments (`C`, `S` for a
    `suggestion` of the exact lines) are held as **pending** until you
    submit the review -- approve, request changes or just comment -- in
    one go, with a summary; they wait for you across restarts. Replies
    (`r`) and resolving a thread (`R`) go straight away. `i` shows only
    what changed since your last review, even across a rebase. The
    checks are listed with how long each took; `Enter` on one opens its
    log, and `r` runs a failed one again. `m` merges -- squashed,
    rebased, or once the checks pass -- and asks twice.

  `dev/gitlab` brings up a containerized GitLab seeded with a project,
  two merge requests and a review thread, to try it against.

## Coding agents

Fenix talks to coding agents over the Agent Client Protocol (ACP), as it
talks to language servers over LSP: Claude Code (through its ACP
adapter, `claude-agent-acp`), Codex (`codex-acp`), Devin (`devin acp`),
Gemini CLI (`gemini --acp`), or any agent you name in `agents.servers`.
Fenix finds the ones installed on `PATH`. [Coding agents](AGENTS.md) is
the guide.

- **The thread** (`SPC a a`) opens beside your code: your prompts, the
  agent's answers and its thinking (folded), each tool call as a card --
  what it read, the diff of what it edited, the output of what it ran --
  and its plan below them. Tool calls in a row are one card, your prompts
  have one of their own, and a question the agent asks is an outlined
  card, its answers on their keys' caps (`j` `k` and Enter choose one, or
  its key). The prompt is a box under the thread, a buffer with Vim's
  keys: `Enter` in Normal mode sends it. A prompt written while the agent
  works waits its turn.
- **Context**: `@` in the prompt mentions a file (its text goes along,
  unsaved edits included, when the agent takes it that way), what you
  selected (`@selection`, from `SPC a e`), the file beside the panel
  (`@file`), the language servers' problems (`@diagnostics`) or the
  working tree's changes (`@diff`). `/` offers the agent's own commands;
  a picture pasted with `Ctrl-V` goes along too. `SPC a d` asks the
  agent to fix the problem on the cursor's line. `A` in an empty commit
  box, in Normal mode, has it write a message for what's staged, in the
  project's style, into the box.
- **Questions**: when the agent asks before an edit or a command, the
  question is a card with its own answers (`y`, `n`, …), and the
  modeline says an agent is waiting on you.
- **Files**: an agent that edits through Fenix writes into the buffer,
  as one undo step, saved as it's made (`agents.write`). One that edits
  the disk itself -- Claude Code -- says so first: Fenix keeps the file as
  it was, and a buffer with no unsaved edits follows the change at once.
  An edit over unsaved work of yours is asked about first; before a
  prompt, Fenix offers to save the project's changed files, since agents
  read from disk (`agents.save_before_prompt`).
- **Agent changes** (`SPC a r`): every file the thread changed, hunk by
  hunk, against what it was before the agent touched it -- whether the
  agent wrote through Fenix, on disk after saying so, or (caught through
  git when its turn ends) without saying so. `a` keeps a hunk, `x` puts
  it back, in the buffer as one undo step. A file the agent made goes to
  the Recycle Bin when rejected. The lines an agent changed are tinted
  in their buffers until kept.
- **Follow** (`SPC a f`): the pane beside the thread shows each file the
  agent works on, at its line.
- **Hand-off** (`SPC a h`): a thread goes on with another agent, the
  conversation so far going with its first prompt (`agents.handoff_kib`).
  A thread whose agent can't take it back is read-only; `C` continues it
  in a new session the same way.
- **Threads** are kept: `SPC a t` lists the project's, and one picked up
  again continues its session where the agent can (resume, or load). A
  pipeline's run is one entry there -- what was asked, the pipeline, how
  it ended, its steps folded under it -- whose summary and whole review
  are a key away; `Alt+A` archives a thread or a run (put away, never
  deleted; `Alt+H` shows them; `SPC a z` from anywhere), and `SPC a l`
  (or `Alt+P`) lists every project's, by project.
  `SPC a i` continues a session started in the agent's own CLI. The
  panel comes back with the session after a restart, the prompt you
  hadn't sent included; the agent starts again when you look at it.
- **A thread per workspace**: the dock comes with you from workspace to
  workspace, and each workspace keeps the thread it showed last -- go
  back to it and the dock shows that one again, kept with the session.
  The others go on in the background: the dock's title says how many
  are at work or waiting on you, they notify when they're done or ask
  you something, and `SPC a T` lists every one at work, in any project,
  and takes you to its workspace.
- **Modes and models** (`SPC a m`, `SPC a M`): the agent's own.
- **Usage** (`SPC a U`): each agent's and thread's turns, time at work,
  tokens and cost -- as far as the agent says them: Claude Code says
  tokens and cost, Codex tokens -- for today, this session and the last
  7 days, with a bar a day. The modeline says it for the agents used this
  session (`◆ claude 12.4k tok · $0.31`, `agents.usage.modeline`), and
  a daily budget notifies at 80% and 100% (`agents.usage.daily_budget`).
- **Commands**: an agent that runs its commands through Fenix (ACP's
  terminals) gets them run in the project, the whole process tree
  stopped on cancel, and its card shows the output as it comes
  (`agents.terminal.output_limit` keeps the end of it). Claude Code runs
  its own.
- **Logins**: an agent that wants one says so in the thread. `SPC a p`
  offers its ways: one the agent does itself, or its own login command
  in a terminal pane under the thread, after which Fenix asks again.
- **Fenix as a tool**: every session gets Fenix as an MCP server
  (`fenix --mcp`, `agents.mcp.fenix`), its tools in toolsets shown as the
  project calls for them (`fenix_toolsets` turns on others):
  - `core`: problems, open files and their unsaved text, the selection,
    definitions, references, hover and symbols, and showing you a file;
  - `lsp` and `refactor`: implementations, call and type hierarchies,
    signature help, code actions, and renames, fixes and formatting by
    the language servers;
  - `git`: status, diffs, log, a commit, blame and staging -- never a
    commit or a push;
  - `search` and `syntax`: a search that sees unsaved text, a replace,
    and the syntax tree's nodes and queries;
  - `tasks`: a task or the test at a line, waited for, with its problems
    and tests;
  - `debug`: launches, breakpoints, starting, stepping, running to a
    line, each answering at the program's next stop;
  - the extensions' tools, resources and prompts.

  Every edit a tool makes goes to Agent changes, like the agent's own.
  What each may do is a rule per class (read, show, edit, run,
  external), toolset or tool (`agents.mcp.allow`): reads are allowed,
  edits and running asked about -- by Fenix, as a card in the thread --
  and a project's rules can only be stricter. Resources (with
  subscriptions) and prompts are there for clients that use them, and
  other MCP clients can use Fenix too, over stdio or HTTP
  (`agents.mcp.http`), under rules of their own. Your own MCP servers
  (`agents.mcp.servers`) are handed to every session too.
- **Pipelines** (`SPC a P`): your next prompt through agents in turn --
  plan (you approve it), build, review, the review's findings sent back
  to be fixed -- each step a thread with its own agent, mode and
  toolsets, their changes one review. Each stops at a gate you can keep
  writing at, until you say go, or run the step again (`r`). A step that
  ends badly -- a command you refused, `SPC a k`, the agent cut off --
  asks at its gate too, and a run that stops is kept, after a restart
  too: `SPC a g` picks it up where it stopped. Also a bug fix, tests
  first, a refactor, and a review of what isn't committed. Your own are
  `pipelines/*.toml`.
- **Questions that show what's asked**: a request to run a command shows
  its own lines, the first five and the last, `v` all of it; no title,
  however many lines or wide characters, pushes the card's answers off
  their rows or past the dock's edge.
- **Agents** (`SPC a p`): a thread with another, a login, a restart.
  It also reads the ACP registry (`agents.registry`) and installs an
  agent from it into Fenix's data folder -- a download whose SHA-256 is
  checked against the registry's, or a package `npx` or `uvx` runs -- and
  uninstalls one. Installed agents are offered beside the ones on
  `PATH`.
  `SPC h a` shows everything said on each connection.
- **API keys** (`SPC a s`): kept in the system's keychain and given to
  every agent as their variable (`agents.secrets`).
- **Extensions** can bring an agent of their own, ask one a question
  (with the branch's diff, a file or the selection attached, and a
  structured answer), offer agents tools, resources and prompts, and
  hear each turn end, and a compose pane can have them write it. The
  Review extension writes a pull request's description and your review's
  summary in their boxes (`A`) this way.

## Agenda and Jira

From the `fenix.agenda` and `fenix.jira` extensions.

- **Agenda** (`SPC A a`): your own tasks on one page with four tabs --
  **Today** (what's running, in progress, due, next up, waiting, and
  what needs you, beside this week's hours), **Board**, **List** and
  **Time** (a week timesheet). A task has its own page: fields edited in
  place, a checklist, what it waits on, notes and Jira comments, and its
  time entries, which can be corrected. `/` searches, `f` filters, `P`
  keeps to the open project (a task filed under a category named like the
  project, or an issue in its Jira project). `n` adds a task in one line
  (`Fix login !high #ui due:fri PROJ-12`); `SPC A h` makes one from the
  selection or line under the cursor and remembers where it came from.
  `SPC A t` stops the clock, resumes the last task or switches; when the
  clock ran while you were away, Fenix asks what to keep. Tasks can be
  linked to Jira issues and stay in step both ways, due dates included;
  time on them is sent as worklogs from the Time tab (`W`). `?` on the
  page lists every key. When `agenda.json` changes on disk -- your
  roaming profile bringing in what another machine did -- the agenda is
  read again rather than overwritten at the next save.
- **Jira** (`SPC j j`): a page of searches -- assigned to you, reported
  by you, watching, recently updated, each tracked project's current
  sprint and open issues, each tracked person's, and any saved JQL --
  with the selected search's issues and a preview. An issue answers the
  agenda's own keys (`s` status through its real transitions, `p`
  priority, `A` assign, `u` due, `C` comment, `T` log time, `a`/`t` add
  to the agenda). `n` creates an issue with the project's real issue
  types and the fields a type requires. `SPC j /` searches, `SPC j g`
  opens a key. Talks to a self-hosted Jira Server/Data Center through a
  personal access token (see [Configuration](CONFIGURATION.md)).

## Notebook and diagrams

From the `fenix.notebook` and `fenix.diagrams` extensions.

- **Notebook** (`SPC n n`): notes, journal days and Mermaid diagrams
  Fenix keeps for you -- making one means giving it a name, never a
  folder. They're plain `.md` and `.mmd` files in the data folder (or
  `notebook.folder`, which can be an Obsidian vault). The page lists them
  pinned first, then newest, with the selected one rendered beside the
  list; `/` filters with words, `tag:`, `type:`, `project:`, `is:todo`,
  `after:`/`before:`; `Tab` steps through chips (notes, diagrams,
  journal, pinned, to do, your top tags, searches you pinned with `s`).
  `t` tags, `r` renames (and every link to it), `P` pins, `D` duplicates,
  `h` lists earlier versions to put back, `p` moves it into the project's
  `docs/`, `x x` deletes to the Recycle Bin, `e` exports, `[`/`]` step
  through journal days. Home lists today's journal, pinned and recent
  entries.
- **Writing**: `SPC n N` makes a note from a template (bench session,
  meeting, decision record, anomaly report, how-to, or your own Markdown
  snippets named `note-...`). Notebook files save themselves a second
  after you stop typing, and the version before each editing session is
  kept. `[[` completes a note's name; `gd` on a link follows it -- to a
  note (and `#heading`), `project:path:line`, a PDF page, `mib:NAME`, an
  agenda task or a URL -- and a link to a note that doesn't exist makes
  it. `SPC n b` shows what links here (and where the name appears
  unlinked, `l` to link it), the outline and the links out. `SPC n l`
  inserts a link, `SPC n y` copies one to the line you're on, `SPC n v`
  pastes the clipboard's picture beside the note.
- **Journal** (`SPC n j`): a note per day, made with what's due in the
  agenda and yesterday's open checkboxes; `SPC m a` refreshes the agenda
  list, `SPC m g` adds the day's commits from your projects. `SPC n c`
  captures a line from anywhere into today's log (or the Inbox, `Tab`),
  as a task with `C-t`, with a link back to where you were. `SPC n t`
  sends a checkbox to the agenda.
- **Finding**: `SPC n /` searches every note and diagram with the same
  syntax as the page's filter; `SPC n #` lists tags; `SPC n p` the notes
  about the project you're in.
- **Reading view** (`SPC m p` beside, `SPC m r` in place): any Markdown
  file rendered -- headings, emphasis, links, tags, lists and checkboxes
  (`x` ticks one in the source), highlighted code, tables, callouts,
  quotes, pictures and diagrams. Beside the source it follows your
  cursor. `K` in a ```` ```mermaid ```` block opens it on the block.
- **Diagrams** (`SPC n d`, or any `.mmd`): pick a type and a starter,
  name it, and it's drawn beside its source as you type (`SPC m p`
  toggles the preview on a `.mmd`). An error is shown on its line and
  the last drawing that worked stays up. The node under the source
  cursor is tinted; in the preview `+`/`-`/`0` zoom, `hjkl` pan, `Tab`
  walks the nodes, `/` finds one, `Enter` goes to its line. `v` on the
  notebook page (or `SPC m v`) opens it on its own. Themes: Mermaid's
  `default`, `neutral`, `dark`, `forest` and `base`, `fenix` (the
  editor theme's colours, the default) and your own
  (`diagrams.themes`); `t`/`SPC m t` writes one into the diagram, `T`
  tries one without writing it. Rendering is native (no browser or
  Node). `![[Diagram]]` embeds one in a note; `SPC n s` saves a
  ```` ```mermaid ```` block to the notebook; `SPC i D` inserts a notebook diagram
  as a block or as an exported SVG and a link.
- **Export** (`e`, `SPC n e`, `SPC m e`): a diagram to the clipboard
  (PNG, SVG, a ```` ```mermaid ```` block, its source) or to SVG, PNG or a `.mmd`
  file; a note to Markdown (links and embeds made to render anywhere,
  pictures copied beside it) or one HTML page (diagrams drawn in,
  pictures inside), or to the clipboard as Markdown or rich text.
  `fenix` and your own themes are written out as `base` and its
  variables. `diagrams.export_with = "mmdc"` hands files to mermaid-cli
  for output identical to mermaid.js. Files are remembered: `again`
  writes them all after an edit.

## VNC and PDF

- **VNC console panes** (`SPC v ...`), from the VNC extension
  (`fenix.vnc`, in the welcome's Lab pack): configure VM hosts in
  `vnc.hosts`, then `SPC v v` fuzzy-picks one by name to open (or bring
  back to the pane you're in) a live VNC connection, as a surface. Each
  session connects once and stays live in the background (instant
  switching thereafter), auto-reconnects with backoff if it drops, and
  asks for updates less often while it's in no pane. Mouse and keyboard
  forward straight to the VM while the pane is focused (`Ctrl-\` to
  release); clipboard is mirrored both ways. `SPC v s` saves the current
  frame as a PNG in `vnc.screenshots`. Remote resizing: resizing the
  pane asks the VM to match its own resolution, falling back to
  stretching when the server doesn't support that or declines a
  particular size. No encryption, and VNC Authentication only with an
  empty password -- trusted-network hosts only.
- **PDF reader** (`SPC r ...`), from the PDF reader extension
  (`fenix.pdf`, in the welcome's Reading pack): a `.pdf` opens like any
  file (typed path, the explorer, a recent file, a CLI argument, a jump)
  on a surface in the focused pane, fitted to its width, its pages
  rendered by `fenix-pdfium`, which comes with Fenix, from PDFium.
  Reading uses Vim's keys over one continuous column of pages: `j`/`k`
  scroll, `Ctrl-d`/`Ctrl-u` and `Ctrl-f`/`Ctrl-b` by half and whole
  screens, `J`/`K` turn the page, `gg`, `G` and `{n}G` go to a page,
  counts repeat. `+`/`-` (and `Ctrl` with the wheel) zoom in steps, `=`
  switches between fit width and fit page, `zw`/`zp`/`z0` pick one. `o`
  opens the outline beside it (folding, the section you're in marked),
  with the search's matches and your marks; `/` searches, highlighting
  every match on the page, and `n`/`N` go through them one by one;
  `m{a}` and `'{a}` set and use marks, and `Ctrl-o` comes back from a
  jump. `SPC r t` picks a heading by name. Pages can be drawn as printed
  or in the theme's colours (`SPC r c`, or `reader.colors`); each PDF
  reopens where you left it, Home lists what you're reading, `yp` copies
  a `file.pdf#page=38` link that `gf` follows from any note, a PDF your
  build rewrites reloads in place, and sessions bring PDF panes back.
  Text can be selected -- by dragging, or `v` and Vim's motions -- and `y`
  copies it with the lines run together; `f` labels every link in sight
  to follow by typing, and a click follows one. `SPC m` lists the
  reader's commands, and `SPC r` works from any pane on the PDF read
  last. Requires `pdfium.dll` (see [Optional external
  tools](BUILDING.md#optional-external-tools)) -- without it, opening a
  PDF says so.
- **Jupyter notebooks**, from the Jupyter extension (`fenix.jupyter`,
  in the welcome's Python pack): an `.ipynb` opens on a page of its cells
  -- code highlighted with its `[n]`, markdown as it reads, outputs below
  each with tracebacks and matplotlib's plots as pictures. Jupyter's
  command-mode keys: `Enter` edits a cell in a pane beside,
  `Shift+Enter` runs it and moves on, `R` runs them all, `a`/`b`/`dd`,
  `m`/`y`, `ii`/`00`. Changes are edits of the notebook's buffer, written
  as Jupyter writes it, so undo and saving are the buffer's. Cells run in
  the notebook's folder on the project's `.venv` (or `jupyter.python`, uv,
  `python3`): on ipykernel when it's installed, on that Python itself
  when it isn't, `input()` asked in the modeline.

## Code intelligence, tasks and debugging

- **Autocompletion**: a popup that's always available, sourced from
  whatever's already been typed in the current buffer (`<C-n>`/`<C-p>`-
  style buffer-word completion, any language) and an optional external
  symbols file (see [Configuration](CONFIGURATION.md)), with whatever
  the buffer's language servers offer. Tcl's options, subcommands,
  built-ins and [Universal Ctags](https://ctags.io/)-scanned project
  definitions (`myns::subns::proc`) come from the Tcl extension
  (`fenix.tcl`), a language server for Tcl files.
- **Language servers (LSP)**: a real `lsp-types`/JSON-RPC client, spawned
  per-language on demand for whichever buffer you open, with a built-in
  default command for Python
  ([`pyright`](https://github.com/microsoft/pyright)'s
  `pyright-langserver`), Rust
  ([`rust-analyzer`](https://rust-analyzer.github.io/)), C/C++
  ([`clangd`](https://clangd.llvm.org/)), Bash
  ([`bash-language-server`](https://github.com/bash-lsp/bash-language-server)),
  JavaScript/TypeScript/TSX
  ([`typescript-language-server`](https://github.com/typescript-language-server/typescript-language-server)),
  Go ([`gopls`](https://pkg.go.dev/golang.org/x/tools/gopls)) and Lua
  ([`lua-language-server`](https://github.com/LuaLS/lua-language-server)) --
  anything else (or an override for one of these) via a `[lsp]` command
  you configure -- see [Configuration](CONFIGURATION.md). A Python server
  is pointed at the project's environment (uv's `.venv`, Poetry's, a
  plain `venv`, else the `python` on PATH) and told again whenever it
  changes -- `uv add`, `uv sync` or a venv created after the server
  started -- so new packages resolve without a restart. Live
  diagnostics (inline severity-colored markup, modeline error/warning
  counts), `gd` go-to-definition, `gr` find-references (populates the
  quickfix list -- `SPC p n`/`SPC p N` steps through it the same way a
  project grep does), `K` hover, `SPC c r` rename, `SPC c a` code
  actions, and `SPC c f`/`SPC c F` reach for the server's own formatter
  before falling back to the structural reindenter below. Completion
  candidates from the server merge straight into the same popup
  autocompletion already opens (`CompletionKind::Lsp`), rather than
  being a separate mechanism. Every one of these degrades gracefully to
  "not available" (not a hard error) when no server is attached, or the
  attached one doesn't advertise that capability. A project can attach
  more than one server to a buffer -- `"additional"` servers in
  `.fenix/tools.json` run beside each language's own, with diagnostics,
  completion, hover, definitions, references and code actions merged
  across them (see [project tool settings](PROJECT_TOOLS.md#additional-language-servers)).
  On Windows, a server
  installed as an npm-style `.cmd` shim (`typescript-language-server`,
  `bash-language-server`, and most other JS-ecosystem tooling) launches
  correctly despite `PATH` resolution quirks Rust's own process-spawning
  otherwise has no answer for. A server that asks for incremental sync
  gets each edit as one ranged change rather than the whole document
  (some, like `arduino-language-server`, accept nothing else). Inside an
  Arduino sketch, C/C++ files go to `arduino-language-server` instead of
  plain `clangd` (see the Arduino bullet).
- **Build/task runner**: `SPC p t` fuzzy-picks a task discovered from the
  focused buffer's project root -- built-in defaults for whichever
  ecosystem markers are present (`cargo build`/`test`/`clippy` for a
  `Cargo.toml`, `pytest`/`ruff check` for a `pyproject.toml`, CMake
  configure/build/`ctest` for a `CMakeLists.txt`, `npm run build`/`test`
  for a `package.json` -- every matching ecosystem contributes its own
  set, not just the first one found), plus the project's own
  tasks from `.fenix/tools.json` (`SPC p ,` edits them). Each row says
  its command line, when the name doesn't already, and where the task
  comes from: `[Fenix]`, the extension that gave it, or `[tools.json]`.
  Runs in a live-streamed single-pane Task Output panel, in a workspace
  of its own that closes with it (`q` or `SPC b d`) (`SPC p T`
  reruns the last task, `SPC p k` ends it early); `cargo build`/`test`/
  `clippy` specifically run with `--message-format=json` so each
  diagnostic's recovered file/line/column feeds the same quickfix list
  a project grep or LSP references already populate (`SPC p n`/
  `SPC p N` steps through them), while the panel itself still shows
  cargo's own human-readable output (its `rendered` field), not raw
  JSON -- every other tool's plain `file:line:col: message` convention
  (gcc/clang/`pytest`/`ctest`) is recovered the same way without
  needing `--message-format=json` at all, and so are Rust's panics
  (`thread 'x' panicked at src/lib.rs:89:9:`) and rustc's own
  `--> file:line:col`. `Enter` on a line of Task Output that names a
  place -- one of those, or a `path:line:col` anywhere in it, such as a
  test's stack -- goes there.
  `SPC p r` runs just the test the cursor is in: a Rust `#[test]`
  (`cargo test -p <package> -- <module::path::name> --exact`, with
  `--test`/`--bin` for an integration test or a binary's), a pytest
  function or `Test` class (`pytest file::Class::test`), or a Go
  `TestXxx` (`go test -run '^TestXxx$' ./dir`), read from the buffer as
  it is, unsaved edits included. `SPC p T` runs it again.
  Task cancellation terminates the process tree on Windows, including children
  holding output pipes. Closing or rerunning a task never waits for reader
  threads. Windows also cleans up tasks when the editor exits abruptly. Output
  from both streams is drained before the result appears; stale events from a
  previous run are ignored. Cleanup has a two-second deadline and reports errors
  rather than leaving the interface waiting indefinitely. A task's descendants
  are terminated when its main process exits, so use a separate terminal for
  background services intended to outlive a build.

- **Debugger (DAP)**: `SPC u u` or F5 starts a real Debug Adapter Protocol
  session for the focused buffer (Python via
  [`debugpy`](https://github.com/microsoft/debugpy)'s
  `python -m debugpy.adapter` -- `pip install debugpy` is the only setup
  needed; other languages through an extension's adapter or the project's
  own), or continues one that's stopped. A project's own launch target comes
  from `.fenix/tools.json`'s `launch` (`SPC p ,` edits it); otherwise the
  extensions' launches are offered, and the one picked is used again next
  time (`SPC u U` asks again).
  - **In the code.** Breakpoints are squares in the gutter (F9 or `SPC u b`),
    the stop a bar beside them, the stopped line tinted, and the selected
    frame's values on chips at the ends of the lines above it.
  - **DEBUG.** A stop puts the editor in DEBUG: `n` `s` `o` step over, in
    and out, `c` continues, `r` runs to the cursor, every other key is
    Normal's, and Esc goes back to Normal still stopped. The F-keys work in
    every mode.
  - **The drawer.** Under the panes: the session's state and the step keys
    on their caps, then the call stack, the variables, the watches and pins,
    the breakpoints and the console, side by side, each a card. `SPC u f`
    goes into it -- the column with the keys is outlined; Enter selects a
    frame (the values in the code move with it) or opens a variable; `SPC u
    e` evaluates in the selected frame, in the box at its foot, the answer
    in the console beside the program's output.
  - **The lens.** `K` on a name while stopped shows its value and what's in
    it; the language server's hover otherwise.
  - **The Ember Trail.** Each stop is kept (`debug.trail_stops`, 200): the
    gutter shows the lines stopped on as a stripe that cools a step at a
    time, a changed value is written in ember with the old one struck, and
    `[t` / `]t` go back and forth along the ribbon under the tabs with the
    code as it was, Enter back to now. A restarted session keeps the trail,
    dimmed; nothing of it is written to disk.
  - **Breakpoints that do more.** A condition (`SPC u B`), a hit count
    (`SPC u h`), a logpoint that writes a message instead of stopping
    (`SPC u l`), off without being removed (`SPC u t`), and the exceptions
    the adapter can stop on (`SPC u x`). Breakpoints, pins (`SPC u P`, a
    value written at its line at every stop), the exceptions chosen and each
    project's last launch are kept in the session file.
  - **Child sessions.** An adapter that runs programs in sessions of their
    own (js-debug's `startDebugging`) has each shown under the one that
    asked for it, the stopped one's frames under it.
- **Key menu**: pause after `SPC` (or `SPC m`, the local leader) and a
  card floats over the dimmed window showing what can come next: the
  chords used lately, the groups (each with how many commands it holds),
  then the commands, or a group's own sections (git's View / Branch &
  remote / This change). Its prompt is the keys pressed so far as caps;
  `:` searches every command by name instead. Vim's `g`, `z`, `]` and `[`
  show in a slim hint bar above the modeline (at the top when the cursor
  is near the bottom), never over the line being edited. Keys are ordered
  by key, so none moves when a label changes (`which_key.order = "label"`
  sorts by what they do). Backspace goes up a level; a group too big for
  the window pages with `Ctrl-n`/`Ctrl-p` instead of hiding anything. It
  waits `which_key.delay_ms` (250 ms) before opening, so a quick
  `SPC f f` never flashes it; once open, deeper levels show at once.
- **Palettes**: every picker is a card floating over the dimmed window,
  matches lit in the accent, its keys in a footer. The file picker shows
  icons, the name then the folder, recent files first, and a bounded
  preview of the selected file beside the list. The command picker
  (`SPC :`) shows `Area › Short name` with the description beneath and
  the keys on caps; it ranks names and areas before descriptions (whole
  words), recent commands first, groups by area, dims the ones that can't
  run here with why, and shows the selected one's keys, menu path and id
  (`C-y` copies it).
- **Motion and polish**: the window opens at once with a launch splash --
  the Fenix mark assembling, then breathing, over a line that fills as
  startup gets further -- drawn from its own thread, so a slow start
  never looks like a hang; it holds still with animations off and only
  `motion.splash = false` hides it. While editing, a jump (`gd`, a
  search, `Ctrl-O`, a picker, a mark, a debugger stop) flashes the line
  it lands on; undo, redo, `.` and `:s` flash what they changed and mark
  where text went; popups fade in rising from where they open and fade
  out; modeline messages fade instead of cutting off, and an error
  flashes the mode rail; background work (a fetch, a task, a Jira sync,
  a language server starting) shows in the modeline beside the mark's
  blades lighting in turn; the mode colour blends between modes; the
  active tab's accent slides to the next tab; sideways scrolling eases;
  a theme change cross-fades. The caret blinks for 30 seconds after the
  last key or click, then stays lit, so an idle window draws nothing --
  nor does a look at the disk, or at Git, that finds nothing new, and
  the extensions' deadline clock sleeps while none of their code runs; an
  extension's layer that moves (a pet walking) is drawn at most 30 times
  a second. `fenix/state`'s `stats` counts frames and wake-ups, to check. `full` adds the caret gliding along a
  motion, unfolded rows opening downwards, and panes moving to a split
  or close. Popups get rounded corners and soft shadows; problems from
  language servers are underlined with a wave, with the cursor line's
  message at its end; an overview ruler down each code pane's right edge
  shows the visible part, search matches, problems by severity (errors,
  warnings, information), Git changes, the cursor and extra cursors -- a
  click on a mark goes to it, anywhere else to that part of the file; sticky scroll pins the headers of the scopes you're
  inside; a Visual selection is rounded and shows its whitespace;
  unfocused panes are dimmed; brackets can be coloured by depth.
  `motion.level` (`SPC t a`) sets how much moves, every animation and
  every piece of polish has its own setting (the Motion and Appearance
  categories of `SPC ,`), and `editor.animations = false` still stops
  them all.
- **Tool status**: `SPC l m` opens a single-pane listing of every
  language with a built-in LSP server or DAP adapter -- the exact
  command that would be launched (a `[lsp]` override if configured,
  else the built-in default), whether it's found on `PATH`, whether a
  session for it is running right now, and, for anything missing, the
  one-line command that installs it (`rustup component add
  rust-analyzer`, `uv tool install pyright`, `npm install -g
  typescript-language-server typescript`, ...) -- the same one the
  doctor (`SPC p h`) offers as its fix. A language server that failed -- couldn't start, crashed,
  or didn't answer `initialize` within 30 seconds -- is listed with why
  and the last lines it wrote to stderr, until `:lsp-restart` tries it
  again. A server is looked for and started on a thread of its own, so a
  slow `PATH` or a server slow to start never holds up the window.
- **Installing a missing language server**: opening a file whose
  built-in server (pyright, rust-analyzer, clangd, bash-language-server,
  typescript-language-server, gopls, lua-language-server) isn't installed
  brings a notice, once a session, saying so and with the command that
  installs it. `SPC l i` (`lsp.install`), or the notice's action
  (`SPC o .`), shows that exact command and asks; `y` runs it in Task
  Output, where you watch it, and once it succeeds the server starts for
  the files that wanted it. Nothing is installed without that `y`. The
  commands need no administrator rights: `rustup component add
  rust-analyzer`, `uv tool install pyright` (else `npm install -g
  pyright`), `npm install -g` for the Bash and TypeScript servers, `go
  install golang.org/x/tools/gopls@latest`, and on Windows `winget` for
  clangd (LLVM) and lua-language-server. Where the installer isn't
  there, or no install exists that Fenix would run for you (clangd and
  lua-language-server on Linux come from your distribution, with
  `sudo`), the notice says what to do and links to it. A server an
  installer put somewhere not yet on Fenix's `PATH` (`~/.cargo/bin`,
  `~/go/bin`, uv's, npm's or winget's folder) is started from there.
  `lsp.offer_install` (on) turns the notice off; `SPC l i` still works.
  A server you named yourself (`[lsp]`, `.fenix/tools.json`) is never
  offered.
- **Symbol picker**: with the Tcl extension, `SPC m s` in a Tcl file opens a fuzzy-find popup listing every
  known Tcl definition (`proc`/`namespace`) by its fully-qualified name,
  sourced from the same [Universal Ctags](https://ctags.io/) scan
  completion draws on -- confirming a selection opens the file it's
  defined in and jumps straight to that line.
- **Indent region**: `SPC c f` reindents the active Visual selection,
  `SPC c F` the whole buffer -- a language server's own formatter first,
  if one's attached and advertises formatting support (see the LSP
  bullet above), falling back to a structural reindent from `{`/`(`/`[`
  nesting depth (Emacs' own `indent-region`, real Vim's `=` operator)
  otherwise, not by shelling out to a per-language external tool. Works
  on any buffer
  regardless of detected language; when one *is* detected, a fresh
  syntax parse excludes every string/comment span from the bracket scan
  so a stray brace inside a string or comment can't throw off the
  result. `SPC` reaches the leader menu from Visual mode as well as
  Normal for this reason, so `SPC c f` can act on a selection without
  leaving it first.
- **Mode menu** (`SPC m`): a menu whose contents depend on what you're
  working in, like Doom Emacs' local leader -- the focused buffer's
  project first, then its language, merged when both apply (the more
  specific one wins a shared key). Arduino sketches get the Arduino
  commands below; Tcl files get, with the MIB extension, its commands
  and, with the Tcl extension, its symbol picker (`SPC m s`) and tag refresh (`SPC m T`). The status line names
  the menu that opened; a buffer with no menu says so. Every other
  `SPC` key is the same everywhere.

## Embedded and space systems

- **Arduino** (`SPC m ...` in a sketch), the `fenix.arduino` extension
  from the registry (the welcome's Lab pack installs it): Arduino projects through
  [Arduino CLI](https://arduino.github.io/arduino-cli/), the engine the
  Arduino IDE uses. `SPC m b` builds and `SPC m u` uploads through the
  task runner, so compiler errors point at the real `.ino` line and land
  in the quickfix list. `SPC m m` opens a serial monitor in a terminal
  pane (type a line and `Enter` to send it); uploading stops it and
  restarts it afterwards, since only one program can hold the port, and
  `SPC m B` sets its speed. `SPC m s` / `SPC m o` / `SPC m p` pick the
  board, its options (a Nano's "Old Bootloader" processor, say) and the
  port -- a single recognized board is found and used on its own.
  `SPC m l` installs from the whole Arduino library index, `SPC m c`
  installs board packages, and `SPC m i` shows the board, port, speed
  and whether completion is ready. `SPC f n` creates a sketch from
  anywhere. The board and port live in the sketch's own `sketch.yaml`,
  so the Arduino IDE and `arduino-cli` agree with Fenix; the modeline
  shows them (`nano · COM4`). Completion, live errors and hover come
  from `arduino-language-server`, which understands `.ino` files the way
  the Arduino builder does and completes from the board's core and every
  included library. `SPC m d` debugs boards that support it (flashing a
  debug build and opening Arduino CLI's GDB console) and says why when
  one can't -- AVR boards (Uno, Nano, Mega) have no debug interface. The
  project doctor says what's missing, whether the board's core is
  installed and whether the board is plugged in, with a fix for each.
- **SCOS-2000 MIB** (`SPC k`), from the MIB extension (`fenix.mib`, in
  the welcome's Mission pack): a project lists its MIB folders in its
  own settings (`mib.roots` in `.fenix/settings.toml`, paths relative to
  it), and everything MIB-related uses the MIBs of the project the
  focused file is in -- a project with the `.dat` tables at its root or
  in `mib/` needs nothing, and your own `mib.roots` apply in one without
  its own. A MIB folder is never a project by itself: it's in the
  project around it (the SCOS-2000 MIB template makes it one). MIBs are read when first needed and again when
  a `.dat` file changes.
  - **ICD issues and XTCE**: a MIB folder is read as the SCOS-2000
    Database Import ICD issue it follows -- 7.x (7.2) by default, or
    6.9, 6.x, 5.x, 4.x -- with every table the issue has, monitoring,
    displays, commanding, verification, parameter sets and sequences
    (`mib.icd`; `auto` works it out from each MIB's column counts, and
    `mib.icd_per_mib` sets one MIB apart). A mission whose tables differ,
    or that adds its own, gives their columns (`mib.columns`). A MIB can
    also be an XTCE 1.0, 1.1 or 1.2 file (`.xml` or `.xtce` as the MIB's
    path): its parameters, packets and commands are read into the same
    tables -- types and the types they extend, calibrations, alarm
    limits, valid ranges, containers with what they extend and include,
    commands with their base command's arguments and assignments, and
    verifiers. Which parameters identify a packet can be named
    (`mib.xtce_fields`) when their names don't say. The MIB page's header
    shows what each MIB was read as.
  - **The MIB page** (`SPC k k`): a tab per kind -- `1` telecommands,
    `2` TC parameters, `3` TM packets, `4` TM parameters, `5`
    calibrations -- each a list with its own columns (PUS type,
    APID, decoded type, unit, calibration...) and a preview of the
    selected row. `/` narrows every tab at once: words match names and
    descriptions (and status texts, units), `field:value` filters a
    column (`type:8`, `apid:0x3F2`, `unit:degC`, `cal:status`, `mib:SIM`,
    or any raw column like `ccf_critical:Y`; `Tab` completes a field
    name). `o` sorts by the next column, `m` shows one MIB of several,
    `!` lists problems -- unreadable files, extra columns, references
    that point nowhere -- each opening its `.dat` line.
  - **Definition pages** (`Enter`, `SPC k t`/`p`/`m`/`n`/`c` by kind,
    `SPC k /` any kind): a telecommand's application data as a bit
    layout and its parameters with type, allowed values and calibration;
    a TC parameter's calibration and the telecommands using it; a
    packet's parameters by byte and bit; a TM parameter's calibration
    (curve, texts, polynomial), limits and the packets carrying it; a
    calibration's content and what uses it. Codes are decoded (`PTC
    3/12` reads `uint16`). Every name is a link: `Enter` follows it,
    `Ctrl-o`/`Ctrl-i` go back and forward, `u` jumps to what uses it,
    `gf` opens the `.dat` line, `y` copies the name.
  - **Inserting a telecommand** (`SPC k i`, or `i` on one): a form with
    every variable argument at once, defaults filled in (or the values
    you used last time), status values cycled with `h`/`l`, repeated
    groups grown with `+`/`-`, each value checked against the MIB (a
    warning never blocks), and the command rendered underneath from the
    project's templates. `Ctrl-Enter` inserts it where the cursor was.
    `SPC k e` reads the call on the cursor's line back into the form and
    puts the edited one in its place. It only writes text; nothing is
    sent anywhere.
  - **In the editor**: `K` on a telecommand, parameter or packet name
    shows its card, `gd` opens its page, and completion offers the
    MIB's names with what they are (`mib.editor_files` limits this to
    some file types).
  - In a Tcl file, `SPC m` keeps its letters: `i` insert, `e` edit the
    call, `t` telecommand, `k` TM packet, `p` TM parameter, `c`
    calibration, `m` the MIB page, `r` read again.
  - **MIB checks**: besides unreadable files, the MIB is checked against
    the standards -- APIDs, packet sizes, overlapping parameters, widths
    against types, PUS identification, checksums, calibrations and time
    formats (`ccsds.checks_off` turns checks off) -- and telecommand
    calls in scripts are checked against it as you type
    (`mib.check_scripts`): unknown mnemonics with the closest names,
    missing or unknown arguments, values out of range.
  - **Services** (`6` on the MIB page): the telecommands and packets by
    PUS service and subtype, named as ECSS-E-ST-70-41C names them.
  - **Generating from the MIB** (`SPC k g`): XTCE (1.2, or 1.1 with
    `mib.xtce_version`), a Wireshark Lua
    dissector, a C header, a Python module that encodes telecommands and
    decodes packets, an ICD in Markdown, or a test vector per
    telecommand, written to the project's `generated/` folder.

- **CCSDS and PUS** (`SPC k`), from the CCSDS extension (`fenix.ccsds`,
  in the welcome's Mission pack): packet tools that follow the project's
  mission settings (`CCSDS & PUS` in `SPC ,`: PUS-C by default or PUS-A,
  the TM time format and epoch, the checksum, the source ID, the frame
  layout, and where `PLF_OFFBY` counts from). Fenix only reads packets;
  it never sends a telecommand.
  - **The packet inspector** (`SPC k d`): the hex under the cursor (or
    the Visual selection) in any spelling -- `0B F2 C1`, `0x0BF2`,
    `\x0b\xf2`, a C array, a dump with an offset column -- decoded
    layer by layer: primary header, PUS header, time, then the MIB's
    packet and parameters with calibrated values and limits, and the
    CRC. The bytes are shown beside the tree, coloured by field. `a`
    reads them as something else -- a TM, TC, AOS or USLP frame (with
    Reed-Solomon correction and de-randomization), a CLTU, a CFDP PDU,
    a CLCW, a time code. A field names the standard defining it, and
    `Enter` opens that standard's PDF at the heading, and `t` on a TM
    parameter follows it through the recording open. `K` on hex in a
    file gives a one-line summary, and `K` on an on-board time
    (`814B878A.8000`, or its octets) says when it was; `SPC k b` or `y`
    in the insert form copies a telecommand's packet bytes.
  - **Time** (`SPC k T`): an on-board time (CUC or CDS) against UTC,
    TAI, GPS, day of year and seconds since the epoch, with leap seconds
    (`ccsds.leap_seconds` for a newer table); type any of them, or
    insert the on-board time. `ccsds.time_correlation` (an on-board time
    and the UTC it matched) moves the epoch on-board times are read from,
    everywhere, and the converter shows what they read uncorrelated.
    `ccsds.clock` puts the time now, as the mission writes it on board,
    in the modeline.
  - **Hex view** (`SPC f x`, and any file that isn't text): a file's
    bytes, view only, with the packet under the cursor outlined, `w`
    to the next packet, `]`/`[` to sync markers, search and goto.
  - **Recordings** (`SPC k f`): a file of packets, frames (with the
    sync marker, randomization and Reed-Solomon found by themselves),
    CLTUs, or records, or a text log with a packet in hex on each line,
    as a list of packets with time, APID, SPID and checks. CLTUs are read
    as a spacecraft's decoder reads them: code blocks until one fails
    its parity (the tail sequence, or a damaged block that cuts the CLTU
    short), then the TC frame's length and FECF, sequence gaps on Type-A
    frames (a retransmission isn't a gap), and the telecommands inside,
    named by the MIB. The decoder corrects one wrong bit per code block
    (`ccsds.tc_bch`: `correct`, or `detect` to turn the block away), and
    a randomized uplink (`ccsds.tc_randomized`, or recognized by `guess`)
    is de-randomized after it. Frames with a failed FECF and CLTUs cut short are
    listed as problems. `f` on a packet opens the CADU or CLTU it came
    in, taken apart layer by layer in the inspector. Tabs list them by
    APID, follow a TM parameter through them (`t`, with a curve, its limit
    crossings -- `c` steps through them -- and `r` for raw values) and
    list problems; on a live source a crossing is said in the modeline; `/` filters (`apid:`, `spid:`,
    `check:bad`...), `]`/`[` jump between sequence gaps, `w` writes the
    packets shown or a parameter's samples.
  - **Live sources** (`SPC k l`): the same page fed by a TCP or UDP
    port, a file being written, or a NATS subject, from `ccsds.sources`.
    Receive only. A source's framing is picked from a list in its form
    (`←`/`→`): `guess` (worked out from the first octets received),
    `packets`, `frames`, `frames fecf` / `frames no-fecf` (a link that
    differs from the frame settings in its FECF), `cltus`, or `records`
    with the record header's size in its own field.
  - **Standards** (`SPC k ?`): the CCSDS and ECSS standards these tools
    refer to, opened from the folder `ccsds.library` names, or where to
    get them. `/` searches every standard's text at once; `Enter` on a
    match opens that standard at its page.
  - **Scripts**: `]d`/`[d` step through a buffer's problems -- a
    language server's, or telecommand calls checked against the MIB.
  - **Mission projects**: the SCOS-2000 MIB template writes a `[ccsds]`
    profile and a `recordings/` folder, and the doctor shows the profile
    and checks the MIB against it (`PID_DFHSIZE` against the PUS header
    and time format, `PID_CHECK` against the checksum) and the standards.

## Themes, terminals and tables

- **Themes**, 29 of them, jumped to directly by name with a fuzzy picker
  (`SPC t p`), persisted. Dark: `Orbit Dark` (Tokyo Night's colours),
  `Tokyo Night Storm`, `Gruvbox Dark`, `Nord`, `Dracula`, `Solarized
  Dark`, `One Dark`, `Monokai`, `GitHub Dark`, `Visual Studio Dark`,
  `Kanagawa`, `Rosé Pine`, `Everforest Dark`, `Ayu Mirage`, `Night Owl`,
  `Material Palenight`, `Zenburn`, and Catppuccin's `Frappé`, `Macchiato`
  and `Mocha`. Light: `Catppuccin Latte`, `GitHub Light`, `One Light`,
  `Solarized Light`, `Gruvbox Light`, `Rosé Pine Dawn`, `Tokyo Night Day`,
  `Visual Studio Light` and `TempleOS`. Each is a `.toml` file
  (`crates/fenix-gui/themes/`), the same format as your own in `themes\`
  beside `settings.toml` (see [configuration](CONFIGURATION.md#your-own-themes)).
  What's read word by word -- body text, identifiers, comments, line
  numbers -- keeps 4.5:1 on each surface it's drawn on. Accents do too
  on a dark page; on a light one they keep 3:1, so a light palette's
  colours stay vivid, and its keywords, strings, functions and types
  stay clearly apart from its body text. A palette's colour is moved
  from the original only as far as that takes, in lightness alone. Two more rules hold across all of
  them, and are pinned by tests: comments sit closer to the background
  than body text does, so they read as quieter rather than as more
  code; and operators and punctuation share an accent that is neither
  the body-text color nor the comment color, so the structure of a line
  is visible. Both used to be violated -- punctuation was body-colored
  (invisible as a distinct thing) or comment-colored (actively
  de-emphasized) depending on the theme, which is most of why a
  brace-and-bracket language like Tcl looked flat.
- **Terminals**, in two shapes, because they answer two different
  questions. `SPC o t` is the **popup panel**: one shell for the whole
  application, a full-width strip along the bottom of the window under
  every existing split, that drops down over whatever you were looking
  at and follows you from workspace to workspace -- for the build you
  start, glance at, and dismiss. `SPC o T` puts a **shell in the focused
  pane** instead: it lives in that pane, in that workspace, beside the
  code it goes with, splits and resizes like any other pane, and is
  still there when you switch away and back. Open as many as you like
  (`*terminal 1*`, `*terminal 2*`, ... in `SPC b b`); numbers are never
  reused, since a recycled one would point at a different shell than the
  one you remembered.

  Both run the shell `terminal.shell` names, with its arguments; left
  empty, PowerShell 7 (`pwsh`) on Windows when it's installed, else
  Windows PowerShell, and `$SHELL` (falling back to `/bin/sh`) elsewhere.
  PowerShell starts without its banner. The 16 ANSI colours are the
  theme's own -- its Git colours for red, green and yellow, its syntax
  accents for blue, magenta and cyan, its text for white, and for black
  a grey that still reads on the page; the bright ones are the same hues,
  livelier -- unless the theme lists its own (`[terminal] ansi`); 256-colour
  and RGB are as the program asks. Bold, dim, italic, underline and
  inverse are drawn, so PowerShell's menu completion shows the item it's
  on and its suggestions from history read as quieter than what you typed. Neither is killed by
  looking away: hiding the panel, or pointing a pane at another buffer,
  leaves the shell and anything running in it going, and coming back
  shows it caught up to wherever it got to. Closing a terminal *buffer*
  (`:q`, `SPC b k`) is the one gesture that ends its shell -- that is
  the point at which nothing could show it again.

  `Ctrl-\` hands the keyboard back to the editor without closing or
  hiding anything (Neovim's own `:terminal` convention), so `SPC w ...`
  can move focus elsewhere while the shell stays on screen; `SPC o T`
  (or a click into the pane) takes it back, and running `exit` hands it
  back on its own. A pane terminal only receives what you type while its
  own pane is focused, so a keystroke meant for the file next door never
  lands in a shell. While a shell has the keyboard the modeline's mode says
  `TERMINAL`, with `Ctrl-\ back to the editor` beside the file name, and
  the editor's caret is hidden behind the panel.

  A terminal buffer holds no text of its own -- what you see is the
  shell's screen grid, rendered directly -- so there is nothing there
  for `:w` to write to a file and nothing Vim's editing commands can
  corrupt.

  **Copy, paste and links.** Dragging across a terminal's text selects
  it; `Ctrl-Shift-C` copies it and `Ctrl-Shift-V` pastes, and a right
  click copies the selection or, with none, pastes. A paste is
  bracketed when the program asked for that, so a shell doesn't run a
  multi-line paste line by line. `Ctrl`-click on a `path:line:col` -- a
  compiler's error, a stack trace, PowerShell's `At C:\x.ps1:12 char:5`
  -- opens the file at that line beside the terminal; on a URL, in the
  browser. A relative path is read from where the shell says it is
  (`OSC 7`, or `OSC 9;9` from a PowerShell prompt), else where it
  started, else the project. Holding `Ctrl` over one underlines it and
  shows a hand. A double click selects a word -- a path, a URL or a hash
  whole -- and a triple click the line; a selection stays on its text as
  more output comes in or the view scrolls back.

  **Keys.** Every key reaches the shell as xterm sends it: `Ctrl`,
  `Shift` and `Alt` on the arrows, Home, End, Page Up and Down and Delete
  (`Ctrl-Left` a word back, `Shift-Right` selecting in PSReadLine),
  `Ctrl-Space` (PowerShell's menu completion), `Shift-Tab`,
  `Ctrl-Backspace` deleting a word, `Alt` as an `ESC` first, F1-F12, and
  the arrows' application mode when a program asks for it. While a debug
  session runs, F5, F10 and F11 still step it.

  **Titles.** A terminal in a pane is titled with what it runs and
  where -- `terminal 1 · pwsh · orbit-ground` -- and the panel says the
  same on the modeline. A shell that marks its prompts (`OSC 133`, as VS
  Code's and Windows Terminal's shell integrations do) adds `· running`
  while a command runs.

  Limitations: no mouse reporting to programs -- covers shells, REPLs,
  pagers and most full-screen tools, not a full terminfo-correct
  implementation. Terminal *queries*
  are answered, though (cursor position, device attributes), which is
  not optional on Windows: ConPTY opens every session by asking where
  the cursor is and produces no further output at all until it is told
  -- an emulator that only listens sits looking at a live shell and an
  empty screen forever.
- **Table/spreadsheet view**: `SPC f t` toggles the focused buffer
  between plain text and an elastic-column table view of its own,
  genuinely tab-separated content -- real elastic tabstops, not a
  padding trick: the renderer expands each real `\t` to the visual
  column its column needs (computed from the widest value currently in
  it, re-measured after every edit), so the file on disk stays exactly
  what you see, always genuinely tab-separated, and ordinary Vim editing
  (`i`, `cw`, ...) between two tabs just works. `]`/`[` jump to the
  next/previous column, `c` fuzzy-finds one by name, and `j`/`k` are
  reinterpreted to move a row while staying in the same visual column --
  plain char-based motion doesn't track "same column" once rows have
  different raw lengths up to it. Built for browsing MIB `.dat` files
  and any other TSV data, but general-purpose.

## Refactor previews

LSP rename and edit-based code actions open a read-only multi-file preview.
For a list of code actions, move to an action and press Enter to preview it.
Press `a` or Enter to apply every proposed text edit in memory, or `q` / Escape
to cancel. Files remain unsaved; use the usual save commands after review.
`SPC c R` (`code.undo_refactor`, or `:undo-refactor`) reverses the latest refactor across all affected buffers, provided
none has since been edited, renamed, or closed. Normal `u` undoes only one file.

Edits validate document versions, exact UTF-16 ranges, overlapping ranges, and
buffer/disk changes before applying. Unopened targets are loaded only on apply.
File create/rename/delete operations, annotated edits, command-based actions, and
lazy action resolution are not supported; unsupported edits are rejected whole.

## Project tool environments

Language servers are scoped by server and project root: each language's
primary server, plus any additional servers a project declares, which can serve
several languages from one process and share a buffer with its primary.
Configure literal executables, argument arrays, working directories, and child
environment values in `.fenix/tools.json` for LSP, DAP, and tasks.
An extension installed, switched on or off, or removed is put in use
at once, in the running editor: its code starts or stops (its pages,
language servers, tasks and checks with it), and its commands, keys,
snippets, templates and launches come and go. Only its themes and
languages wait for the next start, and the Extensions page says so. One
installed from a terminal (`fenix --install-extension`) is noticed and
put in use the same way within a few seconds. An extension's setting it
reads only as it starts (its manifest says `restart = true`) starts that
extension again when it's changed, in the running editor, and the
settings page says so. Those that start with Fenix load once the
window has drawn, so they don't hold it up.
Extensions call each other's services, and a service knows who called
it -- another extension by its id, Fenix, an agent, the control channel
-- and may name who may (`[contributes.service_callers]`), Fenix
refusing anyone else before the extension runs. A service, command or
setting is one extension's or no one's: two claiming one name equally
both lose it, and the Extensions page says so in each one's details.
`SPC q r` restarts Fenix where you are -- the session, unsaved text
included, comes back -- for themes and languages, and for a setting of
Fenix's own only read at start (the settings page marks it).
`:lsp-restart` reloads language services for the current project;
`:lsp-restart NAME` restarts one server. Task rerun history is per project; debugger
and task controls guard against operating on another project's active process.
See [project tool settings](PROJECT_TOOLS.md) for examples and precedence.

## Session restoration

Fenix restores documents, unsaved buffers, workspaces, splits, focus, cursors, and
scroll positions at startup. Use `:session-save` to checkpoint immediately or
`:session-quit` to exit and resume unsaved work next time. Force quit still discards
unsaved work. Missing files and disk conflicts are reported without overwriting
files. See [session restoration](SESSION_RESTORATION.md) for configuration,
recovery behavior, and current limits.

## Native snippets

Insert-mode **Tab** expands `header`, `section`, and Tcl's `proc`, with editable
fields, live mirrors, transformations and date/user/file variables.

`SPC i S` manages them: every snippet by language, the one you're typing
in first, marked built-in, yours or the project's, with a preview of
what the selected one inserts. `n` makes one (its file opens with the
header written), `Enter` edits one, `c` copies a built-in one to yours to
change it, `p` copies one into the project, `d` deletes one to the
Recycle Bin and `t` tries it in the file you came from. `SPC i n` makes
one from the last Visual selection. Saving a `.snippet` file says whether
it works, or why it won't be offered.

They live one file each, in a folder per language: yours in
`%AppData%\fenix\snippets\<language>\`, a project's in
`.fenix\snippets\<language>\` (a project's wins over yours, yours over a
built-in one with the same trigger). See [the snippet guide](SNIPPETS.md)
for syntax, navigation, examples and design details.
