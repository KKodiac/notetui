# notetui

Terminal note-taking app with Obsidian-style vaults and vim modal editing.

## Features

- **Vaults** — point to any directory as a workspace, switch between vaults
- **File tree** — browse, create, rename, move, and delete notes and folders
- **Vim editing** — full modal editing (normal / insert / visual / command)
- **Fuzzy search** — search note filenames across the vault
- **Plain markdown** — `.md` files, no lock-in, compatible with Obsidian

## Install

```sh
brew tap KKodiac/tap
brew install notetui
```

## Keybindings

### File tree

| Key | Action |
|-----|--------|
| `j` / `k` | Navigate up / down |
| `Enter` | Open note |
| `n` | New note |
| `N` | New folder |
| `d` | Delete selected |
| `r` | Rename selected |
| `m` | Move selected |
| `/` | Fuzzy search |
| `v` | Switch vault |
| `Tab` | Toggle sidebar / editor focus |
| `?` | Help |
| `q` | Quit |

### Editor (vim)

| Key | Action |
|-----|--------|
| `i` / `a` / `o` | Enter insert mode |
| `v` / `V` | Enter visual mode |
| `Esc` | Back to normal mode |
| `:w` | Save |
| `:wq` / `ZZ` | Save and return to file tree |
| `dd` / `yy` / `p` | Delete line / yank line / paste |
| `u` / `Ctrl+r` | Undo / redo |
| `Ctrl+S` | Save without leaving editor |
| `e` | Open in `$EDITOR` |

## Build from source

```sh
git clone https://github.com/KKodiac/notetui
cd notetui
cargo build --release
```

## License

MIT
