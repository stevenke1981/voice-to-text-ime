# Voice-to-Text IME 專案進度表

## 里程碑結構
本表對應 `plan.md` 的 M1 (穩定基礎) / M2 (功能完善) / M3 (進階功能) 里程碑。

---

## M1 — 穩定基礎 ✅

### 核心引擎
- [x] 初始化 Rust 專案與 Git 倉庫
- [x] 設定 Candle 框架並強制開啟 CUDA (GPU) 加速
- [x] 整合 `hf-hub` 自動下載量化版 Whisper 模型 (Q4_0)
- [x] 實作 `whisper.rs` 推論引擎，支援多國語言 (預設中文)
- [x] 整合 `melfilters.bytes` 進行高品質頻譜轉換

### 音訊與輸入監聽
- [x] 實作 `audio.rs` 錄音功能，支援 16kHz 自動重取樣 (`rubato`)
- [x] 實作 `main.rs` 全域快捷鍵監聽 (`rdev`)
- [x] 支援「按住說話 (Hold-to-Talk)」與「切換 (Toggle)」模式
- [x] 實作 `enigo` 自動文字輸入模擬

### Windows GUI 介面
- [x] 使用 Slint 實作狀態浮窗 (錄音中 / 辨識中 / 辨識結果)
- [x] 系統托盤 (System Tray) 功能
- [x] 設定面板（語言、模型大小、輸入模式、開機自啟）
- [x] Slint Timer 單次觸發取代手動 thread sleep（timer leak 修正）

### 持續整合
- [x] `.gitignore` 強化（Rust + Windows + IDE）
- [x] `.github/workflows/build.yml` CI 腳本
- [x] `package.ps1` 本機封裝腳本

---

## M2 — 功能完善

### 狀態與設定
- [x] **state.rs 同步 v0.3.0 規格**
  - [x] `hotkey` / `add_punctuation` / `silence_timeout_ms` 欄位
  - [x] `#[serde(default)]` 相容舊 config.json
- [x] **可設定快捷鍵**（Alt / CapsLock / F1-F12）
  - [x] `ui/app.slint` 新增熱鍵 ComboBox
  - [x] `gui.rs` 新增熱鍵讀寫 + callback
  - [x] `main.rs` 熱鍵比對函數 `key_matches_hotkey`
  - [x] `main.rs` 鍵盤監聽執行期讀取 `config.hotkey`

- [ ] **音量指示器** — 視覺化音量條 (Audio visualizer)
- [ ] **靜音偵測 / 自動停止** — 偵測到靜音結束時自動停止
- [ ] **文字歷史記錄** — 儲存最近辨識結果
- [ ] **標點符號控制** — 新增 / 移除句尾標點

---

## M3 — 進階功能

- [ ] **模型快取管理** — 顯示已下載模型，支援刪除
- [ ] **快速語言切換** — 無需開啟設定面板
- [ ] **更細緻的語言支援** — 台語、粵語等
- [ ] **視窗釘選 / 穿透模式**
- [ ] **Windows 安裝包** — MSI 或 Setup.exe

---

## 技術債

- [ ] `State::silence_timeout_ms` 尚未在錄音邏輯中實作
- [ ] `State::add_punctuation` 尚未在轉寫後處理中實作
- [ ] `Ctrl+Alt+M` 切換時應僅發送一次 `StatusChanged`（目前由 listener 發送，應避免 UI 端重複）
- [ ] engine thread 中 `enigo` 的 `key_sequence` 對非英文內容可能有編碼問題
