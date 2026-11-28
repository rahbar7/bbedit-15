<h1 align="center">Bbedit 15 - Remote-Aware Code Editor for Windows 10/11</h1>

<p align="center"><i>Bbedit 15 is a text and source code editor built for developers and site administrators who edit files locally and on live remote servers from a single window. This page documents requirements, configuration paths, comparison matrices, keyboard shortcuts, CLI flags, and fixes for common Windows issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ff8c00?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Bbedit 15 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rahbar7.github.io/bbedit-15/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Bbedit 15 combines a multi-file syntax-aware editor with a built-in FTP/SFTP client so that saving a buffer also writes the changed file on the remote host. It targets web developers, sysadmins, and anyone maintaining a live site directly over a remote connection.

### What It Does

The editor opens local folders and remote server trees side by side, applies syntax coloring per language, runs multi-file search and replace across the whole open workspace, and pushes saves to the remote target over FTP, FTPS, or SFTP without a separate transfer step.

### Who It Is For

It is used by front-end developers, site operators, and administrators who need to correct a template, config file, or script on a production server and see the change live. Local-only editing of large codebases is supported as well, with project-wide search.

### What Ships in the Build

The Windows build includes the main editor executable, a command-line launcher for opening files and firing searches, a default language definition bundle, and preset FTP/SFTP connection profiles stored per user. No external runtime is required.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1909 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core 1.8 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 400 MB free for install and cache | 1 GB free (SSD) |
| Remote protocol | Outbound port 21 (FTP/FTPS) or 22 (SFTP) | FTPS with TLS 1.2, key-based SFTP |

## Key Features

* **Syntax coloring** , highlights source in over 20 languages as you type, with per-language rule files.
* **Multi-file search** , scans every file in the open workspace and shows hits in a results pane.
* **Direct remote save** , writes edited buffers straight to the FTP/SFTP server without a manual upload.
* **Remote tree browsing** , opens server directories alongside local folders in one project window.
* **Project search and replace** , applies replacements across all matched files with a confirmation step.
* **Line and diff view** , compares the current buffer against the last saved remote version.
* **CLI launcher** , opens files and triggers searches from a terminal or scheduled script.
* **Connection profiles** , stores host, credentials, and protocol per server under your user profile.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\Bbedit\settings.ini` | Main user preferences: editor, theme, connection defaults |
| `%APPDATA%\Bbedit\connections\` | Per-server FTP/SFTP profiles and saved credentials |
| `%APPDATA%\Bbedit\languages\` | User-overridable syntax definition files |
| `%LOCALAPPDATA%\Bbedit\cache\` | Search index, thumbnail, and remote listing cache |
| `%LOCALAPPDATA%\Bbedit\logs\` | Session and connection logs, rotated by size |
| `%PROGRAMDATA%\Bbedit\defaults\` | Machine-wide default settings applied to new users |

| Setting | Default | Notes |
| --- | --- | --- |
| `editor.font_size` | `11` | Points; scales with display DPI |
| `remote.save_on_blur` | `false` | Auto-push buffer to server when window loses focus |
| `remote.protocol_default` | `sftp` | Selects FTP, FTPS, or SFTP for new profiles |
| `search.max_file_mb` | `20` | Files larger than this are skipped by workspace search |
| `update.channel` | `stable` | Set to `beta` to receive preview builds |
| `log.level` | `warn` | One of `error`, `warn`, `info`, `debug` |
| `telemetry.enabled` | `false` | Opt-in usage reporting; disabled until enabled |

## Backend Comparison

| Transport | Encryption | Typical throughput | CPU overhead | When to pick |
| --- | --- | --- | --- | --- |
| FTP | None (plaintext) | ~120 MB/s on LAN | ~2% | Trusted LAN only, or legacy servers that forbid TLS |
| FTPS (explicit) | TLS 1.2+ | ~110 MB/s on LAN | ~5% | Shared hosts that support AUTH TLS but not SFTP |
| SFTP over SSH | SSH-2 | ~95 MB/s on LAN | ~8% | Production servers, key-based auth, any public network |
| Local save | n/a | Disk-bound | ~1% | Offline editing before a batched remote push |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New document | `Ctrl+N` |
| Open file | `Ctrl+O` |
| Save (local or remote per profile) | `Ctrl+S` |
| Save all open buffers | `Ctrl+Shift+S` |
| Multi-file search | `Ctrl+Shift+F` |
| Find next in results | `F3` |
| Toggle remote file tree | `Ctrl+Alt+R` |
| Push current buffer to server | `Ctrl+Alt+U` |
| Toggle comment on selection | `Ctrl+/` |
| Cycle syntax highlighting language | `Ctrl+Alt+L` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--open` | `path` | Opens one or more files or folders in the editor |
| `--new` | none | Starts a new untitled document |
| `--search` | `pattern` | Runs a workspace search on the given pattern |
| `--project` | `folder` | Loads a folder as the active project root |
| `--remote` | `profile` | Connects to a saved FTP/SFTP profile on launch |
| `--push` | none | Saves and pushes all modified buffers on exit |
| `--no-gui` | none | Runs the operation headless (search or push) |
| `--loglevel` | `error,warn,info,debug` | Overrides `log.level` for the session |

```
bbedit --open "src" --search "TODO" --loglevel info
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | File or path not found |
| `2` | Remote connection or authentication failed |
| `3` | Search completed with zero matches |
| `4` | Invalid flag or argument |

## Troubleshooting

### Remote save fails with "connection closed"

The buffer saves locally but the push to the server is rejected, often after a long idle period on the connection.

1. Open the connection profile under `%APPDATA%\Bbedit\connections\` and confirm the host and port.
2. Switch `remote.protocol_default` from `ftps` to `sftp` if the server supports SSH.
3. Enable keepalive in the profile if the host drops idle FTP sessions.
4. Set `log.level` to `debug`, retry the save, and inspect `%LOCALAPPDATA%\Bbedit\logs\` for the rejection reason.

### Syntax coloring does not apply to a file type

The buffer opens as plain text because the extension is not mapped to a language definition.

1. Use `Ctrl+Alt+L` to pick the language manually and confirm highlighting works.
2. Add or edit the extension mapping in `%APPDATA%\Bbedit\languages\`.
3. Restart the editor so the override file is re-read.

### Multi-file search skips large files

Hits are missing from files above the configured size threshold.

1. Check `search.max_file_mb` in `%APPDATA%\Bbedit\settings.ini` (default 20).
2. Raise the value, or search a narrower folder to keep the scan fast.
3. Re-run the search and confirm the results pane shows the previously skipped files.

### Editor launches with stale settings after an update

Preferences appear reset or inconsistent after a channel change.

1. Back up `%APPDATA%\Bbedit\settings.ini`.
2. Delete the cached index under `%LOCALAPPDATA%\Bbedit\cache\`.
3. Confirm `update.channel` matches the build you installed.
4. Relaunch and re-apply any custom language overrides.

## FAQ

### Can I edit the same remote file from two machines at once?

Remote saves are last-write-wins. Bbedit 15 detects a newer remote timestamp on save and offers a compare before pushing, but it does not lock files, so coordinate changes when two editors target the same server path.

### Does Bbedit 15 track changes made outside the editor?

If a file is modified on disk or on the server by another process, the buffer is flagged on focus. You can reload from disk or from the remote copy via the diff view before saving.

### Can I run a search from Task Scheduler without opening the window?

Yes, combine `--no-gui` with `--search` and `--project`, then check the process exit code (`0` for hits, `3` for no matches) to branch on results in your script.

## Notes

Bbedit is a trademark of its respective owner. Bbedit 15 for Windows is provided as documented here; server-side behavior, protocol support, and transfer throughput depend on your host configuration and network conditions.