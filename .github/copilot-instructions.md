# Data Alchemist Rust migration

- The React/Vite frontend remains in `frontend/` and must keep its existing `/api` contract.
- Rust services are in `rust/simulation/` and `rust/backend/`.
- Preserve the PostgreSQL schema and player asset field names.
- The Rust backend must expose the existing `/api/player/{userId}/...` routes.
- Use `cargo fmt --check` and `cargo check --workspace` for Rust validation.
- Keep changes focused and run the smallest relevant test or build after each implementation step.
