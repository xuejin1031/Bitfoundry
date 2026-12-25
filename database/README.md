# Database

This folder contains the PostgreSQL schema used by the backend.

## Main Tables

- `users`
- `player_assets`
- `scripts`
- `market_history`

## Apply Schema

```powershell
psql -U postgres -d data_alchemist -f database/schema.sql
```

## Notes

- `player_assets` stores the player's gameplay state.
- The Rust backend uses SQLx and applies schema.sql at startup.
- The project currently uses `data_alchemist` as the local database name.
