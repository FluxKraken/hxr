

# hx-remote | hxr

`hx-remote` is a small Unix-only bridge for opening files in new or already-running
[Helix](https://helix-editor.com/) sessions. It uses a Unix-domain socket for local
commands and Helix's LSP `window/showDocument` support to open and focus files.

The installed executable is named `hxr`:

```console
hxr README.md
hxr --listen --name main
hxr --status
hxr --open 0:src/main.rs main:Cargo.toml
hxr --open src/main.rs:50:12
hxr --stop --index 0
git diff | hxr --stdin-name changes.diff --open -
```

## Install

Helix 24.03 or newer is required.

```console
cargo install hx-remote
```

You can also clone this repository and install from the local copy.

```console
git clone https://github.com/FluxKraken/hxr.git
cd hxr
cargo install --path .
```

### Helix LSP Config

Add this once to `~/.config/helix/languages.toml` (or print the snippet with
`hxr --print-config`; a copy is also in `examples/helix/languages.toml`):

```toml
[language-server.hx-remote]
command = "hxr"
args = ["--lsp"]

[[language]]
name = "hx-remote"
scope = "source.hx-remote"
file-types = ["hxremote"]
language-servers = ["hx-remote"]
```

You can check that Helix sees the executable with:

```console
hx --health hx-remote
```

## Use

To start a receiving Helix instance and open files in one command, pass the
paths directly:

```console
hxr README.md
hxr src/main.rs:50:12 Cargo.toml
```

This launches Helix with the requested files followed by the bridge's sentinel
buffer. Several files may be passed. In the normal layout Helix focuses the
first one; when using `--helix-arg=--vsplit` or `--helix-arg=--hsplit`, the last
requested split is focused. The sentinel starts the bridge in the background.
Use `--` before a filename that begins with a hyphen, for example
`hxr -- -notes.md`.

The original two-command workflow remains available. Start the receiving Helix
instance from the directory you want to use as its workspace:

```console
hxr --listen
```

This creates and opens a small sentinel file under the user cache directory.
Keep that buffer open: its language server is the bridge. From another process,
shell, or file explorer, open files in that instance with:

```console
hxr --open /absolute/path/to/file
```

Relative paths are resolved by the sending `hxr` process, so file explorers may
pass either relative or absolute paths. Several files may be sent in one call;
Helix focuses the last one.

Positions use one-based line and column numbers in either workflow:

```console
hxr src/main.rs:50:12
hxr --open src/main.rs:50
hxr --open src/main.rs:50:12
```

To open piped text, use `-`. The bridge keeps a temporary file alive for the
rest of the Helix session. `--stdin-name` supplies a filename for syntax
detection:

```console
git diff | hxr --stdin-name working-tree.diff --open -
```

### Managing Multiple Instances

You can run multiple `hxr` sessions concurrently. `hxr` maintains a registry of active instances, allowing you to name them or target them easily.

To start a named session, use the `--name` flag:
```console
hxr --listen --name main
hxr --listen --name kide
```

You can view all running instances, including their PIDs and zero-based indexes, by running:
```console
$ hxr --status
Active instances:
[0] pid 12345 "main" - /run/user/1000/hx-remote-main.sock
[1] pid 54321 "kide" - /run/user/1000/hx-remote-kide.sock
```

When opening files, `hxr` makes targeting instances seamless:
- **Single Instance:** If there is exactly one `hxr` session running, a simple `hxr --open file.txt` will automatically detect and use it.
- **Prefix Syntax:** If you have multiple sessions, you can target specific ones by prepending the zero-based index or name to the file path:
  ```console
  hxr --open 0:src/main.rs kide:Cargo.toml
  ```
- **CLI Flags:** You can also target instances explicitly using `--name`, `--index`, or `--pid`. This is supported for any command (`--open`, `--status`, `--stop`):
  ```console
  hxr --open --index 0 src/main.rs
  hxr --stop --name kide
  ```

If you prefer localized or completely isolated configurations, you can use the `--local` flag to drop a local `hxr.sock` in your current working directory. You can also explicitly set `HXR_SOCKET` or pass `--socket PATH`.

Extra Helix arguments can be supplied when launching a session by repeating
`--helix-arg`:

```console
hxr --helix-arg=-w --helix-arg=/tmp/helix-working-directory --listen
hxr --helix-arg=-w --helix-arg=/tmp/helix-working-directory README.md
```

Check whether the selected socket is open and accepting connections with:

```console
hxr --status
```

The command exits successfully while a listener is present and unsuccessfully
otherwise. Stop the bridge sidecar gracefully with `hxr --stop`. If it is not
responding normally, `hxr --stop --force` terminates it immediately. These commands will
automatically target the single running instance if only one is active, or you can 
target a specific server using `--name`, `--index`, `--pid`, `--socket`, or `HXR_SOCKET`. 
They do not close Helix itself.

## How it works

When paths are passed directly, `hxr` launches Helix with those files followed
by the `.hxremote` sentinel buffer (or reverses that file order for a split
layout). This keeps a requested file focused while Helix starts `hxr --lsp` for
the sentinel in the background. That process performs the minimal LSP
initialization handshake and listens on a local Unix socket. Later, `hxr --open`
sends a path to the socket, and the sidecar emits a `window/showDocument` request
with `takeFocus = true`. The socket is permissioned to the current user (`0600`)
and stale socket files are removed safely at startup.
