# ADR-001: Restructure QuickShelf as Standalone TUI Framework with Plugin Architecture

**Status:** Proposed
**Date:** 2026-12-06
**Deciders:** XEHhq team

## Context

QuickShelf currently exists as a single repository containing both:
1. The core TUI framework (ratatui-based terminal UI with mouse/keyboard control)
2. DevDots-specific applications (Image Shelf, Config Screen, App Launcher)

This coupling creates several problems:
- DevDots-specific code (image management, shortcut handling, config TUI) lives in the QuickShelf repo
- QuickShelf cannot be easily reused for other TUI applications
- DevDots cannot easily maintain their own custom screens without forking QuickShelf
- The plugin trait exists but is not fully utilized for built-in screens

The goal is to make QuickShelf a Hyprland-like TUI framework where anyone can build TUI apps/widgets/plugins, similar to how Hyprland is a compositor framework for Wayland compositors.

## Decision

Restructure into three separate repositories under XEHhq:

1. **quickShelf (core framework)** - Pure TUI framework library at `github.com/XEHhq/quickShelf`
   - Core ratatui-based TUI engine with mouse/keyboard event handling
   - Plugin system (`ShelfPlugin` trait) for custom screens
   - IPC mechanism for external control
   - Configuration system (theme, layout, keybindings)
   - Built-in utilities: thumbnail generation, icon resolution, drag-and-drop helpers
   - No built-in "shelf" application logic

2. **devdots-image-shelf** - DevDots Image Shelf plugin at `github.com/XEHhq/devdots-image-shelf`
   - Implements `ShelfPlugin` for image management
   - Image drop zone, preview, drag-out to external apps
   - Image grid/list views with thumbnails
   - Persistent storage in DevDots data directory

3. **devdots-config-screen** - DevDots Config Screen plugin at `github.com/XEHhq/devdots-config-screen`
   - Implements `ShelfPlugin` for configuration UI
   - Theme selector, layout editor, keybinding mapper
   - Saves to DevDots config directory

4. **devdots-launcher** (optional) - DevDots App Launcher plugin at `github.com/XEHhq/devdots-launcher`
   - Implements `ShelfPlugin` for app shortcuts
   - System app picker (rofi/dmenu integration)
   - Shortcut management, drag-reorder, launch

The main QuickShelf binary becomes a minimal launcher that:
- Loads plugins from config-specified paths
- Runs the plugin's TUI
- Handles IPC for external commands

## Options considered

### Option A: Keep monolithic (current state)
| Dimension | Assessment |
|---|---|
| Complexity | Low (no changes) |
| Cost | Zero immediate effort |
| Scalability | Poor - DevDots changes require QuickShelf releases |
| Team familiarity | High - current architecture known |

**Pros:** No work required
**Cons:** Tight coupling, cannot reuse framework, DevDots blocked on QuickShelf releases

### Option B: Framework + plugins in same repo (multi-crate workspace)
| Dimension | Assessment |
|---|---|
| Complexity | Medium - workspace setup, internal dependencies |
| Cost | Moderate - refactor to workspace |
| Scalability | Medium - plugins still tied to framework repo |
| Team familiarity | Medium - Cargo workspaces known |

**Pros:** Single repo, easier CI, atomic commits
**Cons:** Plugins cannot be independently versioned, DevDots still coupled to framework repo

### Option C: Separate repositories (chosen)
| Dimension | Assessment |
|---|---|
| Complexity | High - multiple repos, versioning, publishing |
| Cost | High initial effort |
| Scalability | Excellent - fully independent development |
| Team familiarity | Low - new workflow |

**Pros:** True separation of concerns, independent versioning, framework reusable by anyone, DevDots owns their plugins
**Cons:** More repos to manage, plugin version compatibility, publishing workflow

## Trade-off analysis

The key trade-off is initial effort vs long-term flexibility. Option C requires the most upfront work but provides:
- QuickShelf becomes a general-purpose TUI framework (like Hyprland for compositors)
- DevDots can iterate on image shelf/config without touching framework code
- Third parties can build plugins without forking
- Clear ownership boundaries

The plugin trait (`ShelfPlugin`) already exists in `lib.rs` and is the right abstraction. The built-in config mode and TUI app should become example/plugins, not core framework code.

## Consequences

### What becomes easier
- Building new TUI applications on QuickShelf framework
- DevDots maintaining their own screens independently
- Third-party plugin development
- Framework stability (core changes don't break plugins if trait stable)
- Testing framework in isolation

### What becomes harder
- Coordinating releases across 3-4 repositories
- Plugin compatibility when framework trait changes
- Initial setup and CI/CD for multiple repos
- Discovery of plugins (need registry or documentation)

### What to revisit
- Plugin registry/discovery mechanism when 5+ plugins exist
- Semantic versioning policy for `ShelfPlugin` trait
- Whether to provide a plugin template repository

## Action items
1. [ ] Create new repository `quickShelf-core` (or keep `quickShelf` as framework)
2. [ ] Extract core framework: `lib.rs`, `tui.rs` (core engine), `config.rs`, `themes.rs`, `ipc.rs`, `shortcuts.rs` (as utilities), `images.rs` (as utilities)
3. [ ] Move `config_mode` to `devdots-config-screen` plugin
4. [ ] Move shelf TUI (`run_tui`, `TuiApp`) to `devdots-image-shelf` + `devdots-launcher` plugins
5. [ ] Create minimal `quick-shelf` binary that loads plugins from config
6. [ ] Set up GitHub Actions CI for each repository
7. [ ] Update DevDots installer to fetch plugins from XEHhq repos
8. [ ] Document plugin development guide
9. [ ] Create example plugin template repository