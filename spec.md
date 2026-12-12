# Voice-to-Text IME — 技術規格
初始建立：2026-05-03
當前版本：v0.2.0

---

## 系統架構

```
┌─────────────────────────────────────────────────────────┐
│                       main.rs                           │
│                                                         │
│  ┌──────────────┐   engine_tx   ┌──────────────────┐   │
│  │ Keyboard     │ ─────────────▶│ Engine Thread    │   │
│  │ Listener     │               │  AudioRecorder   │   │
│  │ (rdev hook)  │               │  WhisperEngine   │   │
│  └──────────────┘               │  Enigo (type)    │   │
│                                 └────────┬─────────┘   │
│                                   gui_tx │              │
│                                          ▼              │
│  ┌──────────────┐    gui_tx     ┌──────────────────┐   │
│  │ Tray Menu    │ ─────────────▶│ GUI Thread       │   │
│  │ Listener     │               │ (Slint event     │   │
│  └──────────────┘               │  loop - main)    │   │
│                                 └──────────────────┘   │
└─────────────────────────────────────────────────────────┘
```

### 執行緒

| Thread | 職責 | 通道 |
|--------|------|------|
| main (GUI) | Slint event loop、tray icon 存活 | gui_rx 接收 |
| keyboard_listener | rdev 全域鍵盤 hook | → engine_tx |
| engine | AudioRecorder + WhisperEngine + Enigo | engine_rx 接收，→ gui_tx |
| menu_listener | tray menu MenuEvent | → gui_tx |
| tray_icon_listener | TrayIconEvent (左鍵點擊) | → slint invoke |
| app_event_listener | 將 gui_rx 事件 dispatch 到 Slint | gui_rx 接收 |

---

## 模組規格

### `src/state.rs`

**AppEvent 枚舉**
```
StartRecording      — 開始錄音指令
StopRecording       — 停止錄音指令
TranscriptionResult(String) — 辨識完成，帶文字內容
StatusChanged(String)       — 狀態訊息更新
UpdateConfig(UserConfig)    — 設定變更
TrayQuit            — 從 tray 退出
TrayToggleSettings  — 從 tray 開/關設定面板
```

**UserConfig 結構**
```
mode: Mode (HoldToTalk | Toggle)
language: String ("zh" | "en" | "ja" | "ko" | "auto")
model_size: String ("tiny" | "base" | "small")
hotkey: HotkeyConfig  [v0.3.0 新增]
add_punctuation: bool [v0.3.0 新增]
silence_timeout_ms: u32 [v0.3.0 新增]
```

**儲存位置**：exe 同目錄的 `config.json`（JSON 格式）

---

### `src/whisper.rs`

**WhisperEngine::new(model_size, language)**
- 裝置選擇順序：CUDA → CPU（v0.2.1 修正，目前 v0.1.0 強制 CUDA）
- 模型來源：HuggingFace Hub，GGUF quantized Q4_0
- Model ID mapping:
  - tiny  → `oxide-lab/whisper-tiny-GGUF` / `openai/whisper-tiny`
  - base  → `oxide-lab/whisper-base-GGUF` / `openai/whisper-base`
  - small → `oxide-lab/whisper-small-GGUF` / `openai/whisper-small`

**WhisperEngine::transcribe(&[f32]) → Result<String>**
- 輸入：16kHz、mono、f32 PCM
- 解碼：Greedy（argmax），max_target_positions 步
- Token 序列：`<|startoftranscript|>` `<|lang|>` `<|transcribe|>` `<|notimestamps|>` → decode until EOT (50257)
- 已知限制：無 beam search、無重複懲罰

**v0.2.1 修正規格（待實作）**：
```rust
// 裝置選擇 fallback
let device = Device::new_cuda(0)
    .unwrap_or(Device::Cpu);
```

---

### `src/audio.rs`

**AudioRecorder**
- 使用 cpal default input device
- 錄音時自動偵測系統 sample rate，停止時 resample 到 16kHz
- Resampler：rubato SincFixedIn，Blackman-Harris 2 window
- 注意：目前未處理多聲道（stereo → mono mixing 缺失）

**start_recording()**
- 清空 buffer
- 建立 cpal input stream（f32 callback）
- play() 啟動

**stop_recording() → Vec<f32>**
- drop stream（停止錄音）
- 若 sample_rate != 16000 則 resample
- 回傳 16kHz mono f32 PCM

---

### `src/main.rs` — 鍵盤監聽邏輯

**目前快捷鍵**
- `Alt` (HoldToTalk)：按住錄音，放開停止辨識
- `Alt` (Toggle)：第一次按啟動，第二次按停止
- `Ctrl+Alt+M`：切換 HoldToTalk / Toggle 模式

**BUG-002 修正規格**：
```
Alt 按下時，若 ctrl == true，則不觸發錄音
（Ctrl+Alt+M 的 Alt 不應啟動錄音）
```

修正後 keyboard listener Alt press 邏輯：
```
if alt pressed && !key_down:
  key_down = true
  if ctrl == true:
    return  # 等待 M 鍵
  match mode:
    HoldToTalk → StartRecording
    Toggle     → toggle recording
```

**BUG-001 修正規格**：
engine thread 用 `match` 包裝初始化，失敗時送 StatusChanged 並繼續等待（不 panic）：
```
match WhisperEngine::new(...):
  Ok(e)  → use engine
  Err(e) → send StatusChanged("模型初始化失敗: {e}")
           wait for next UpdateConfig to retry
```

---

### `src/gui.rs`

**run_gui 流程**
1. 建立 VoiceInputWindow（Slint component）
2. apply_config 套用初始設定
3. 設定 settings_visible = false，hide window
4. wire_ui_callbacks — 綁定所有 UI 回調
5. start_menu_listener — tray menu 監聽
6. start_app_event_listener — AppEvent → UI 更新
7. start_tray_icon_listener — tray 左鍵點擊 → show settings
8. slint::run_event_loop_until_quit

**狀態顯示 (status_kind)**
```
0 = 就緒 (灰色 ◎)
1 = 錄音中 (紅色 ●)
2 = 辨識中 (藍色 …)
3 = 完成 (綠色 ✓)
```

**自動隱藏**：TranscriptionResult / StatusChanged 後 2500ms 自動隱藏（若 settings 未開啟）

---

### `src/tray.rs`

- 系統匣圖示：程式產生的 32×32 RGBA 麥克風圖示
- 選單項目：「設定 (Settings)」、「離開 (Quit)」
- 左鍵點擊：開啟設定面板

---

### `ui/app.slint`

**VoiceInputWindow properties**
```
settings-visible: bool
autostart-enabled: bool
mode-index: int (0=按住說話, 1=切換模式)
language-index: int (0=中文, 1=English, 2=日本語, 3=한국어)
model-index: int (0=Tiny, 1=Base, 2=Small)
status-text: string
result-text: string
status-kind: int (0-3)
```

**兩個視圖**：
- `settings-visible = true`：高度 390px，顯示完整設定
- `settings-visible = false`：高度 118px，僅顯示狀態列

**Callbacks**
```
close-requested()
mode-changed(string)
language-changed(string)
model-changed(string)
autostart-changed(bool)
```

---

## 編譯環境需求（已驗證）

> 最後驗證：2026-05-03，編譯結果：✅ 成功

### 必要軟體

| 軟體 | 版本 | 安裝位置 | 備註 |
|------|------|---------|------|
| Rust (stable) | 1.94.1+ | rustup | target: `x86_64-pc-windows-msvc` |
| Visual Studio 2026 Community | 18.4.3 | `C:\Program Files\Microsoft Visual Studio\18\Community` | 安裝「使用 C++ 的桌面開發」工作負載 |
| MSVC 工具集 | **14.44.35207** (VS 2022 17.14) | VS 安裝管理員 > 個別元件 | **不可用 14.50** — CUDA 12.8 拒絕 VS 2026 (_MSC_VER≥1950) |
| Windows SDK | 10.0.26100.0 | 透過 VS 安裝 | 含 ucrt / um lib |
| CUDA Toolkit | 12.6 或 **12.8** | `C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\` | nvcc.exe 須可執行 |
| NVIDIA GPU Driver | 595.97+ | NVIDIA | 支援 CUDA 12.x |

### 環境變數（由 `.cargo/config.toml` 自動設定）

| 變數 | 值 |
|------|-----|
| `LIB` | MSVC 14.44 lib\x64 + WinSDK ucrt\x64 + um\x64 |
| `INCLUDE` | MSVC 14.44 include + WinSDK ucrt/um/shared include |
| `CUDA_PATH` | `C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v12.8` |

### PATH 需求（`dev.ps1` 自動設定，或手動加入系統 PATH）

```
C:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\14.44.35207\bin\HostX64\x64
C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v12.8\bin
```

### 建置方法

```powershell
# 方法 1（推薦）：使用 dev.ps1 一鍵設定環境後編譯
.\dev.ps1 build
.\dev.ps1 check
.\dev.ps1 run

# 方法 2：從 VS 2026 Developer PowerShell 執行（需手動加 CUDA 路徑）
# Start > "Developer PowerShell for VS 2026"
$env:PATH += ";C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v12.8\bin"
cargo build

# 方法 3：手動設定環境（見 dev.ps1 內容）
```

### 已知版本衝突

| 問題 | 原因 | 解法 |
|------|------|------|
| `msvcrt.lib not found` | VS 2026 未被 cargo/cc 自動偵測，`/LIBPATH:` 未傳遞給 link.exe | 用 `.cargo/config.toml` 設定 `LIB` |
| `unsupported Microsoft Visual Studio version` (nvcc) | CUDA 12.8 只支援到 VS 2022 (_MSC_VER≤1940+)，14.50 的 _MSC_VER=1950 超出 | 改用 MSVC **14.44** (cl.exe)；nvcc 會讀到相容版本號 |
| `cl.exe not found in PATH` | nvcc 需要 cl.exe 在 PATH 中才能編譯 .cu 檔 | 將 MSVC bin 加入 PATH |
| `CUDA_PATH not set` | candle-core build.rs 找不到 CUDA toolkit | 設定 `CUDA_PATH` 環境變數 |

---

## 依賴版本

| Crate | 版本 | 用途 |
|-------|------|------|
| candle-core | 0.8.4 (cuda feature) | ML 推論框架 |
| candle-transformers | 0.8.4 | Whisper 模型 |
| hf-hub | 0.3.2 | 下載 HuggingFace 模型 |
| tokenizers | 0.19.1 | Whisper tokenizer |
| cpal | 0.15.2 | 跨平台音訊輸入 |
| rubato | 0.14 | 音訊重採樣 |
| rdev | 0.5.3 | 全域鍵盤 hook |
| enigo | 0.1.2 | 模擬鍵盤輸入文字 |
| slint | 1.12 | GUI framework |
| tray-icon | 0.14 | Windows 系統匣 |
| crossbeam-channel | 0.5 | 執行緒間通訊 |
| serde / serde_json | 1.0 | 設定序列化 |
| winreg | 0.52 | 開機自動啟動（Registry） |
| anyhow | 1.0 | 錯誤處理 |

---

## 檔案結構

```
voice-to-text-ime/
├── Cargo.toml
├── build.rs              # Slint build script
├── melfilters.bytes      # Whisper mel filter 參數
├── plan.md               # 開發計劃
├── spec.md               # 技術規格（本文件）
├── dev.ps1               # 開發環境一鍵設定腳本（Windows PowerShell）
├── .cargo/
│   └── config.toml       # LIB / INCLUDE / CUDA_PATH 環境變數設定
├── src/
│   ├── main.rs           # 入口、執行緒協調、鍵盤監聽
│   ├── state.rs          # AppEvent、UserConfig、config 讀寫
│   ├── audio.rs          # AudioRecorder（cpal + rubato）
│   ├── whisper.rs        # WhisperEngine（candle）
│   ├── gui.rs            # Slint GUI 邏輯
│   ├── tray.rs           # 系統匣設定
│   └── autostart.rs      # 開機自動啟動（Registry）
└── ui/
    └── app.slint         # Slint UI 定義
```

---

## 變更歷史

| 版本 | 日期 | 內容 | 影響範圍 |
|------|------|------|----------|
| v0.2.1 | 2026-05-03 | 新增編譯環境需求章節（VS 2026 + CUDA 衝突分析與解法） | spec.md, .cargo/config.toml, dev.ps1 |
| v0.2.0 | 2026-05-03 | 建立 spec.md，完整記錄現有架構與已知問題 | — |
| v0.1.0 | 2026-04-26 | 初始版本 | — |
