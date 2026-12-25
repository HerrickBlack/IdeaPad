# IdeaPad

IdeaPad is a lightweight Markdown scratchpad for capturing ideas, notes, and feature drafts. It combines a focused editing experience with Markdown preview and styled PDF export.



<img width="1284" height="795" alt="image" src="https://github.com/user-attachments/assets/f7e8cba7-af48-42cc-87dd-83c07df89483" />


<img width="1284" height="795" alt="image" src="https://github.com/user-attachments/assets/5c6fd088-6768-4294-b823-3d0800a5d1c1" />




## Features

- Markdown editing with monospace, no-wrap text
- Live Markdown preview
- Markdown formatting toolbar
- Undo and redo
- Open, save, and save-as workflows
- Styled Markdown-to-PDF export
- Editor zoom and status information
- Custom title bar with window controls
- Keyboard shortcuts
- About dialog

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Open | Ctrl+O |
| Save | Ctrl+S |
| Save As | Ctrl+Shift+S |
| Export PDF | Ctrl+E |
| Undo | Ctrl+Z |
| Redo | Ctrl+Y or Ctrl+Shift+Z |
| Toggle preview | Ctrl+P |
| About | Ctrl+I |
| Indent | Tab |

## Requirements

- Windows
- Rust 1.89 or newer
- Cargo

## Build and run

From the repository root:

```powershell
cargo run
```

To create an optimized executable:

```powershell
cargo build --release
```

The release executable is generated under `target\release\`.

## Create the Windows installer

1. Install [Inno Setup 6 or 7](https://jrsoftware.org/isdl.php).
2. From the repository root, run:

   ```powershell
   .\installer\build-release.ps1
   ```

The script builds `target\release\IdeaPad.exe` and creates `dist\IdeaPad-0.1.2-Setup.exe`.

The installer project is [installer\IdeaPad.iss](installer/IdeaPad.iss). Update `AppVersion` and `Cargo.toml` together for later releases.

## PDF export

Export As PDF opens a save dialog and converts the Markdown document into a styled PDF. The exporter preserves Markdown structure such as headings, paragraphs, lists, blockquotes, code blocks, and tables.

## Project structure

- `src/main.rs` — application UI and core behavior
- `vendor/cpui` — vendored CPUI dependency used for native textarea Tab behavior
- `Cargo.toml` — dependencies and local CPUI patch

## Status

IdeaPad is in active development. This repository's first release is an early preview and may include incomplete workflows or platform limitations.
