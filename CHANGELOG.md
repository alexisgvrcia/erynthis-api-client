## v0.3.0

- Rebuilt the client as a native Rust and GPUI application with Cargo.
- Save requests, folders, environments, response history, and settings locally in `workspace.json`.
- Added HTML response previews and kept the original source available in Raw mode.
- Fixed menus over HTML, kept the preview visible while resizing panels, and prevented request menu clicks from starting a drag.
- Centered dialogs, added subtle transitions and a Reduce motion setting, and clarified disabled button and copy states.
- Fixed query parameters, authorization headers, duplicate response headers, and edits made while requests are sending.
- Configured release packaging for universal macOS, Windows x86-64, and Linux x86-64.

## v0.2.0 (2026-01-26)

- fix: remove shadow from execute request button
- refactor: dropdowns to use useOutsideClick hook
- feat: add isDragging prop to ResponsePanel and ResponseBodyTab
- feat: remove framer-motion and custom animations
- refactor: UI classes for consistency and remove transitions
- fix: z-index class in modal backdrop
- chore: remove 'Create Request' button from sidebar
- refactor: drag-resize logic and update app icons
- refactor: updater hook and improve button accessibility
- format: update app icon and refactor multiple components
- fix: update TitleBar styles for text and button hover
- feat: add global hotkeys for new and send request actions
- fix: remove babel-plugin-react-compiler dependency
- fix: remove UpdaterHandler and update UI components
- fix: update Add button tooltip and styling in sidebar header
- feat: add update status footer and enhance auto-updater hook
- feat: add release script and update Tauri config
- feat: add platform detection hook and improve accessibility
- chore: remove redundant title attributes from UI components
- fix: update styles, theme border logic, and add react-compiler
- feat: add auto-update support using Tauri updater plugin
- feat: add dynamic theme color support and hexToRgba utility
- feat: add customizable syntax highlighting themes
- chore: update header tab colors and remove focus-ring styles
- fix: improve sidebar layout and add custom scrollbars
- feat: add keyboard shortcut to Settings menu item
- feat: add native menu integration and improve settings UX
- feat: add system theme support and refactor settings types
- refactor: settings config and update imports
- chore: remove ToggleMode component
- feat: add settings modal with general and appearance tabs
- chore: update biome check script to remove --write flag
- refactor: component structure and update dependencies
- refactor: UI components and improve drag-and-drop in sidebar
- refactor: responsive layout and remove use-media-query hook
- fix: enable window transparency and adjust traffic light position
- fix: use portal for modal rendering and adjust sidebar margin
- refactor: UI styles for consistency and compactness
- fix: switch to pnpm and update ignore files

