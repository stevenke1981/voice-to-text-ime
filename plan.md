# Voice-to-Text IME — 開發計劃
初始建立：2026-05-03
當前版本：v0.2.0

---

## 專案目標

Windows 原生語音輸入法 (IME)，按快捷鍵即可錄音並將辨識結果直接輸入到任何應用程式。

---

## 里程碑

### M1 — 穩定基礎（優先修復）
> 目標：讓應用程式在沒有 CUDA 的機器上也能正常運作

- [x] **[BUG-CRITICAL] 快捷鍵無反應根本原因** — `whisper.rs` 強制要求 CUDA，engine thread 崩潰後 channel 斷開，快捷鍵送出事件卻無人接收
  - 修復：`Device::new_cuda(0).unwrap_or(Device::Cpu)` CPU fallback
  - 檔案：`src/whisper.rs` ✅ 已修

- [x] **[BUG] Ctrl+Alt+M 觸發錄音** — Alt keypress 先於 M keypress 處理，導致按 Ctrl+Alt+M 時意外啟動錄音
  - 修復：`if !key_down && !ctrl` — Ctrl 按住時 Alt 不觸發錄音
  - 檔案：`src/main.rs` ✅ 已修

- [x] **[BUG] engine thread 崩潰無通知** — engine thread panic 後用戶沒有任何提示
  - 修復：WhisperEngine::new 失敗時送 StatusChanged("模型載入失敗: ...")
  - 檔案：`src/main.rs` ✅ 已修

### M2 — 功能完善
> 目標：提供完整的日常使用體驗

- [ ] **可設定快捷鍵** — 讓用戶在設定中自訂錄音觸發按鍵（預設 Alt，支援 F1-F12、Caps Lock 等）
  - 檔案：`src/state.rs`、`src/main.rs`、`ui/app.slint`

- [ ] **音量指示器** — 錄音時顯示即時音量 bar，確認麥克風有在收音
  - 需要從 audio thread 傳送音量峰值到 GUI
  - 檔案：`src/audio.rs`、`src/state.rs`、`ui/app.slint`

- [ ] **靜音偵測 / 自動停止** — 超過 N 秒靜音後自動停止錄音（防止忘記放開）
  - 檔案：`src/audio.rs`

- [ ] **文字歷史記錄** — 保存最近 20 筆辨識結果，可點擊複製
  - 檔案：`src/state.rs`、`ui/app.slint`

- [ ] **標點符號控制** — 設定是否在辨識文字末尾加句號
  - 檔案：`src/state.rs`、`src/main.rs`

### M3 — 進階功能
> 目標：進一步提升準確度與可用性

- [ ] **模型本地快取管理** — 顯示已下載的模型、提供刪除選項
  - 檔案：`src/whisper.rs`、`ui/app.slint`

- [ ] **自動語言偵測** — 讓 Whisper 自動判斷語言（不設定 lang token）
  - 檔案：`src/whisper.rs`

- [ ] **更多辨識後處理選項** — 全形/半形轉換、首字大寫、去除重複詞等
  - 新增：`src/postprocess.rs`

- [ ] **系統通知** — 模型載入完成、錯誤發生時顯示 Windows 通知
  - 使用：`notify-rust` 或 Windows API

- [ ] **多模型並行** — 後台預載下一個模型，切換時無等待
  - 檔案：`src/whisper.rs`

---

## 目前已知問題清單

| ID | 嚴重度 | 描述 | 狀態 |
|----|--------|------|------|
| BUG-001 | CRITICAL | 無 CUDA → engine thread 崩潰 → 快捷鍵無反應 | ✅ 已修 (v0.2.1) |
| BUG-002 | HIGH | Ctrl+Alt+M 意外觸發錄音 | ✅ 已修 (v0.2.1) |
| BUG-003 | MEDIUM | engine thread crash 無錯誤通知給用戶 | ✅ 已修 (v0.2.1) |
| BUG-004 | LOW | 多聲道音訊輸入未降為單聲道（目前只取 channel[0]） | 待確認 |

---

## 技術債

- `whisper.rs` greedy decoding 效率低，沒有 beam search
- `audio.rs` 的 resample 使用 `input.len()` 作為 chunk size，對大型音訊可能 OOM
- `gui.rs` 的 `hide_status_later` 每次都 spawn 新 thread（應改用 timer）

---

## 變更歷史

| 版本 | 日期 | 內容 | 影響範圍 |
|------|------|------|----------|
| v0.2.1 | 2026-05-03 | 修復 BUG-001/002/003（CPU fallback、Ctrl+Alt+M、engine crash 通知） | src/whisper.rs, src/main.rs |
| v0.2.0 | 2026-05-03 | 建立 plan.md，分析現有 bug 與缺少功能 | — |
| v0.1.0 | 2026-04-26 | 初始版本（Slint GUI、Whisper、tray icon） | — |
