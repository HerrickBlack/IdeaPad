# IdeaPad

IdeaPad is a lightweight Markdown scratchpad for capturing ideas, notes, and feature drafts. It combines a focused editing experience with Markdown preview and styled PDF export.

> Current release: **v0.1.0**
>
> Current in-development build: **1007**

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

## PDF export

Export As PDF opens a save dialog and converts the Markdown document into a styled PDF. The exporter preserves Markdown structure such as headings, paragraphs, lists, blockquotes, code blocks, and tables.

## Project structure

- `src/main.rs` — application UI and core behavior
- `vendor/cpui` — vendored CPUI dependency used for native textarea Tab behavior
- `Cargo.toml` — dependencies and local CPUI patch

## Status

IdeaPad is in active development. This repository's first release is an early preview and may include incomplete workflows or platform limitations.
