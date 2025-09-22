# Agent Guidelines for FinalPass

## Build/Test Commands
- `pnpm dev` - Start development server
- `pnpm build` - Build for production (runs TypeScript compilation + Vite build)
- `pnpm preview` - Preview production build
- `pnpm tauri dev` - Run Tauri app in development
- `pnpm tauri build` - Build Tauri app for production
- `cargo test` - Run Rust tests (in src-tauri/)
- `cargo clippy` - Run Rust linting

## Code Style Guidelines

### TypeScript/React
- Use function declarations for components: `function App() {}`
- Import React hooks from "react": `import { useState } from "react"`
- Use double quotes for strings
- Prefer `async function` over arrow functions for async operations
- Use camelCase for variables and functions
- TypeScript strict mode enabled - handle all type errors
- No unused locals/parameters allowed (enforced by tsconfig)

### Rust
- Follow standard Rust conventions (snake_case, proper error handling)
- Use `#[tauri::command]` for commands exposed to frontend
- Include descriptive comments for public functions
- All structs used in Tauri events must derive Clone and Serialize
- Use `use tauri::Emitter` for window.emit() functionality

### Safety Guidelines
- Demo mode only - no real device access
- Always prefix unused parameters with underscore
- Include safety checks for device access
- Use confirmation dialogs for destructive operations