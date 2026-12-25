# 位元煉金廠（Bitfoundry）

玩家在 React 介面採集資料、加工成黃金，再升級 CPU、儲存空間、黃金效率與收集器。

| 元件 | 位置 | 本機預設 |
| --- | --- | --- |
| React / Vite 前端 | `frontend/` | http://localhost:5173 |
| Rust / Axum 玩家 API | `rust/backend/` | http://127.0.0.1:8080 |
| Rust / Axum 模擬服務 | `rust/simulation/` | http://127.0.0.1:8001 |
| PostgreSQL | `database/schema.sql` | localhost:5432 |

Vite 將 `/api` 轉送到玩家 API。後端透過 SQLx 保存資產，每五秒執行自動加工與採集。模擬服務負責採集量、加工收益和市場事件。模擬服務暫時無法連線時，後端會使用本地預設值。

## 在 Windows 啟動

安裝 Rust stable、Node.js（含 npm）與 PostgreSQL 16。首次使用時建立資料庫：

```powershell
createdb -h localhost -U postgres data_alchemist
```

後端預設使用 `postgres://postgres@localhost:5432/data_alchemist`。若資料庫需要密碼，請在本機啟動前設定 `$env:DATABASE_URL` 指向自己的資料庫。後端啟動時會套用建表 SQL，並沿用資料庫中的玩家資產。每個遊戲資料庫只啟動一個後端，以免重複執行排程。

在專案根目錄執行：

```powershell
.\start-all.bat
```

PowerShell 也可直接執行 `.\start-all.ps1`。腳本檢查連接埠、建置兩個 Rust 程式，等服務就緒後啟動 Vite 並開啟瀏覽器。在啟動視窗按 Ctrl+C 結束。

## 分別啟動

從專案根目錄，在三個終端機分別執行：

```powershell
cargo run --locked --manifest-path rust/Cargo.toml -p data-alchemist-simulation
```

```powershell
cargo run --locked --manifest-path rust/Cargo.toml -p data-alchemist-backend
```

```powershell
cd frontend
npm ci
npm run dev
```

手動啟動時可透過 `SIMULATION_BIND`、`BACKEND_BIND` 調整監聽位址（格式為 `IP:port`），並用 `SIMULATION_URL` 指定後端呼叫模擬服務的 HTTP 網址。

## API

玩家路徑前綴為 `/api/player/{userId}`。預設前端玩家為 `1`。

| 方法 | 路徑 | 用途 |
| --- | --- | --- |
| POST | `/initialize` | 建立玩家，已有玩家則讀取目前資產 |
| GET | `/assets` | 讀取資產 |
| POST | `/collect` | 採集，可傳查詢參數 `riskLevel`、`dataAmount` |
| POST | `/process` | 加工，可傳查詢參數 `dataAmount`，省略時加工全部庫存 |
| POST | `/upgrade/{kind}` | 升級，可用值為 `cpu`、`storage`、`gold-efficiency`、`collector` |
| GET | `/market-events` | 取得市場事件 |

模擬服務提供 `GET /health`、`GET /market-events`、`POST /simulate-crawl` 和 `POST /simulate-processing`。

## 驗證遊戲流程

啟動連到測試資料庫的兩個 Rust 服務，再以尚未建立的玩家 ID 執行下列命令。測試會實際建立玩家、採集、加工和購買四種升級，也會等待背景排程並檢查市場事件。

```powershell
.\verify-flow.ps1 -ApiBase http://127.0.0.1:8080 -SimulationBase http://127.0.0.1:8001 -PlayerId 101
```
