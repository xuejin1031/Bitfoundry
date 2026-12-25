import { useEffect, useState } from 'react';

const API_BASE = import.meta.env.VITE_API_BASE || '';
const USER_ID = 1;
const API_ROOT = `${API_BASE}/api/player/${USER_ID}`;
const EVENTS = [
  '資料中心狀態穩定，產線維持高效率運作。',
  '市場波動帶來新商機，持續擴張你的資產。',
  '自動化系統回報良好，資源週轉率正在提升。',
  '高價值資料已入庫，下一次處理將更有價值。',
  '基礎建設升級完成，帝國規模持續擴張。'
];

function App() {
  const [assets, setAssets] = useState(null);
  const [loading, setLoading] = useState(true);
  const [message, setMessage] = useState('正在啟動你的數據帝國...');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    initializePlayer();
    const interval = setInterval(loadAssets, 5000);
    return () => clearInterval(interval);
  }, []);

  async function initializePlayer() {
    setLoading(true);
    try {
      const response = await fetch(`${API_ROOT}/initialize`, { method: 'POST' });
      if (!response.ok) {
        throw new Error('initialize failed');
      }
      await loadAssets();
      setMessage('歡迎回來，指揮官。數據帝國已上線。');
    } catch (error) {
      setMessage('無法連線到後端服務，請確認伺服器已啟動。');
    } finally {
      setLoading(false);
    }
  }

  async function loadAssets() {
    try {
      const response = await fetch(`${API_ROOT}/assets`);
      if (!response.ok) {
        setMessage('目前無法讀取玩家資產。');
        return;
      }
      const data = await response.json();
      setAssets(data);
    } catch (error) {
      setMessage('資產同步失敗，請檢查後端狀態。');
    }
  }

  async function performAction(endpoint, successText) {
    if (busy) return;
    setBusy(true);
    setMessage('操作執行中，請稍候...');

    try {
      const response = await fetch(`${API_ROOT}/${endpoint}`, { method: 'POST' });
      if (!response.ok) {
        const errorText = await response.text();
        setMessage(errorText || '操作失敗，請稍後再試。');
        return;
      }

      const data = await response.json();
      setAssets(data);
      setMessage(successText || EVENTS[Math.floor(Math.random() * EVENTS.length)]);
    } catch (error) {
      setMessage('網路錯誤，請重新整理頁面。');
    } finally {
      setBusy(false);
    }
  }

  function getStorageStatus() {
    if (!assets) return '讀取中...';
    return `${assets.usedStorage} / ${assets.storageCapacity}`;
  }

  function getGoldEfficiencyText() {
    if (!assets) return '1.0x';
    const level = assets.goldEfficiencyLevel ?? 1;
    const multiplier = (1 + (level - 1) * 0.2).toFixed(1);
    return `${multiplier}x`;
  }

  function getCpuUpgradeCost() {
    if (!assets) return 300;
    return assets.currentCpu * 100 + 200;
  }

  function getStorageUpgradeCost() {
    if (!assets) return 400;
    return Math.floor(assets.storageCapacity / 2 + 150);
  }

  function getGoldEfficiencyUpgradeCost() {
    if (!assets) return 400;
    const level = assets.goldEfficiencyLevel ?? 1;
    return level * 150 + 250;
  }

  function getCollectorUpgradeCost() {
    if (!assets) return 300;
    const level = assets.collectorLevel ?? 0;
    return level * 200 + 300;
  }

  if (loading || !assets) {
    return (
      <div className="min-h-screen bg-slate-950 text-slate-100 flex items-center justify-center px-4">
        <div className="rounded-3xl border border-slate-700 bg-slate-900/95 p-10 shadow-2xl shadow-slate-950/50 max-w-md w-full text-center">
          <h1 className="text-3xl font-semibold mb-4">位元煉金廠</h1>
          <p className="text-slate-400">{message}</p>
          <div className="mt-8 inline-flex items-center rounded-full bg-slate-800 px-5 py-3 text-slate-300">
            <span className="mr-3 h-3 w-3 animate-pulse rounded-full bg-emerald-400"></span>
            載入中...
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-800 text-slate-100 px-4 py-8">
      <div className="mx-auto max-w-6xl">
        <header className="mb-8 rounded-[2rem] border border-slate-700/60 bg-slate-900/80 p-8 shadow-2xl shadow-slate-950/40 backdrop-blur-md">
          <h1 className="text-4xl font-black tracking-tight text-emerald-300">位元煉金廠</h1>
          <p className="mt-3 max-w-2xl text-slate-300">
            擴張你的資料中心，採集原始數據並轉換成金幣。升級 CPU、Storage、金幣效率與收集器，打造高週轉的數據帝國。
          </p>
        </header>

        <section className="grid gap-6 xl:grid-cols-[1.5fr_1fr]">
          <div className="space-y-6">
            <div className="rounded-[2rem] border border-slate-700/60 bg-slate-900/85 p-6 shadow-xl shadow-slate-950/20">
              <div className="flex items-start justify-between gap-4">
                <div>
                  <p className="text-sm uppercase tracking-[0.25em] text-emerald-400">資源面板</p>
                  <h2 className="mt-3 text-3xl font-semibold">當前資產</h2>
                </div>
                <span className="rounded-full bg-emerald-500/15 px-4 py-2 text-emerald-200">Auto 每 5 秒更新</span>
              </div>

              <div className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                <StatCard label="金幣" value={assets.gold} tone="text-amber-300" />
                <StatCard label="原始數據" value={assets.totalData} tone="text-cyan-300" />
                <StatCard label="儲存空間" value={getStorageStatus()} tone="text-slate-100" />
                <StatCard label="CPU / RAM" value={`${assets.currentCpu}c / ${assets.currentRam}GB`} tone="text-emerald-200" />
                <StatCard label="金幣效率等級" value={`Lv.${assets.goldEfficiencyLevel ?? 1}`} tone="text-rose-200" />
                <StatCard label="金幣收益倍率" value={getGoldEfficiencyText()} tone="text-amber-200" />
                <StatCard label="收集器等級" value={`Lv.${assets.collectorLevel ?? 0}`} tone="text-sky-200" />
              </div>
            </div>

            <div className="rounded-[2rem] border border-slate-700/60 bg-slate-900/85 p-6 shadow-xl shadow-slate-950/20">
              <h3 className="text-xl font-semibold text-slate-100">系統動態</h3>
              <p className="mt-4 text-slate-300">{message}</p>
              <div className="mt-5 rounded-3xl bg-slate-950/80 p-5 text-slate-300">
                <p className="text-sm uppercase tracking-[0.18em] text-slate-500">提示</p>
                <p className="mt-2 leading-7">
                  金幣效率會放大處理數據時的收益。收集器則會每 5 秒自動採集一次原始數據，直到儲存空間用滿為止。
                </p>
              </div>
            </div>
          </div>

          <div className="space-y-6">
            <div className="rounded-[2rem] border border-slate-700/60 bg-slate-900/85 p-6 shadow-xl shadow-slate-950/20">
              <h3 className="text-xl font-semibold text-slate-100">快速操作</h3>
              <div className="mt-6 grid gap-4">
                <ActionButton
                  busy={busy}
                  title="採集數據"
                  subtitle="快速提取原始數據並存入系統"
                  costLabel="不消耗金幣"
                  className="bg-emerald-500 hover:bg-emerald-400"
                  onClick={() => performAction('collect', '已採集原始數據，儲存已更新。')}
                />
                <ActionButton
                  busy={busy}
                  title="處理數據"
                  subtitle="將原始數據轉為金幣並回收 Storage"
                  costLabel="不消耗金幣"
                  className="bg-cyan-500 hover:bg-cyan-400"
                  onClick={() => performAction('process', '數據已處理為金幣，資源已釋放。')}
                />
                <ActionButton
                  busy={busy}
                  title="升級 CPU"
                  subtitle="消耗金幣升級運算核心"
                  costLabel={`需要 ${getCpuUpgradeCost()} 金幣`}
                  className="bg-violet-500 hover:bg-violet-400"
                  onClick={() => performAction('upgrade/cpu', 'CPU 升級成功，處理倍率提升。')}
                />
                <ActionButton
                  busy={busy}
                  title="升級 Storage"
                  subtitle="增加最大儲存容量"
                  costLabel={`需要 ${getStorageUpgradeCost()} 金幣`}
                  className="bg-amber-500 hover:bg-amber-400"
                  onClick={() => performAction('upgrade/storage', '儲存擴充完成，可以攜帶更多數據。')}
                />
                <ActionButton
                  busy={busy}
                  title="升級金幣效率"
                  subtitle="提高每次處理數據時的金幣收益"
                  costLabel={`需要 ${getGoldEfficiencyUpgradeCost()} 金幣`}
                  className="bg-rose-500 hover:bg-rose-400"
                  onClick={() => performAction('upgrade/gold-efficiency', '金幣效率升級成功，後續收益提升。')}
                />
                <ActionButton
                  busy={busy}
                  title="升級收集器"
                  subtitle="自動幫玩家定期收集原始數據"
                  costLabel={`需要 ${getCollectorUpgradeCost()} 金幣`}
                  className="bg-sky-500 hover:bg-sky-400"
                  onClick={() => performAction('upgrade/collector', '收集器已啟動，系統將自動採集原始數據。')}
                />
              </div>
            </div>

            <div className="rounded-[2rem] border border-slate-700/60 bg-slate-900/85 p-6 shadow-xl shadow-slate-950/20">
              <h3 className="text-xl font-semibold text-slate-100">遊戲目標</h3>
              <ul className="mt-4 space-y-3 text-slate-300">
                <li>建構穩定的資料管道，持續採集與處理數據。</li>
                <li>平衡 CPU、Storage、金幣效率與收集器升級，最大化收益。</li>
                <li>打造高週轉、高產值的雲端數據帝國。</li>
              </ul>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}

function StatCard({ label, value, tone }) {
  return (
    <div className="rounded-3xl border border-slate-700/60 bg-slate-950/70 p-5">
      <p className="text-sm text-slate-400">{label}</p>
      <p className={`mt-3 text-3xl font-semibold ${tone}`}>{value}</p>
    </div>
  );
}

function ActionButton({ busy, title, subtitle, costLabel, className, onClick }) {
  return (
    <button
      disabled={busy}
      onClick={onClick}
      className={`rounded-3xl px-5 py-4 text-left font-semibold text-slate-950 transition disabled:cursor-not-allowed disabled:opacity-50 ${className}`}
    >
      {title}
      <span className="block text-sm font-medium text-slate-800">{subtitle}</span>
      <span className="mt-2 block text-xs font-semibold uppercase tracking-[0.18em] text-slate-700">{costLabel}</span>
    </button>
  );
}

export default App;
