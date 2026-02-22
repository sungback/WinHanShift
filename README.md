# WinHanShift (Shift+Space IME Toggle)

윈도우 11 환경에서 `Shift + Space` 조합으로 한/영 전환을 수행하는 초경량 백그라운드 유틸리티입니다.

## 🚀 특징
* **가벼움**: Rust 언어와 네이티브 Win32 API(`windows-sys`)만을 사용하여 개발되어 실행 파일 크기가 **99KB**이며, 백그라운드 메모리 점유율을 1MB 내외로 최소화했습니다.
* **성능**: 무거운 프레임워크나 런타임을 요구하지 않으며 이벤트 루프(Message Loop)에서만 동작하여 CPU 자원을 거의 소모하지 않습니다.
* **심플함**: 별도의 복잡한 설정창이 존재하지 않고, 오직 시스템 트레이 아이콘을 통해 작동 상태를 확인하거나 종료할 수 있습니다.

## ⚙️ 구현 원리
1. **Global Keyboard Hook (WH_KEYBOARD_LL)**
   `SetWindowsHookExW` API를 사용하여 윈도우 OS 수준에서 입력되는 모든 키보드 이벤트를 가로챕니다.
2. **Shift + Space 감지 및 이벤트 합성**
   * 사용자가 언어 전환을 위해 `Shift`를 누른 상태에서 `Space`를 누르면, 훅(Hook) 함수가 이를 감지합니다.
   * 원래 시스템으로 전달되어야 할 `Space` 키 입력 이벤트를 차단(막기)합니다.
   * 대신 `SendInput` API를 사용하여 한/영 변환 키(`VK_HANGUL`)가 눌렸다 떼어지는 가상 이벤트를 발생시켜 OS의 IME 상태를 변경합니다.
3. **Hidden Window & Tray Icon**
   프로그램은 보이지 않는 더미 윈도우(Hidden Window)를 생성하고 윈도우 메시지를 수신합니다. 이 윈도우는 트레이 아이콘(시스템 트레이)에 `WinHanShift` 아이콘을 등록하고, 트레이 아이콘을 우클릭하거나 더블클릭(`WM_RBUTTONUP`, `WM_LBUTTONDBLCLK`)하면 프로그램을 완전히 종료(`PostQuitMessage`)하는 데 사용됩니다.

## 🛠 코드 구조 (`src/main.rs`)
- `hook_callback`: 키보드 이벤트를 전역적으로 감지하여 특정 단축키(Shift+Space)를 `VK_HANGUL` 가상 키 입력으로 변환.
- `window_proc`: 트레이 아이콘의 마우스 클릭 이벤트 등 프로그램 메시지 루프 처리를 담당.
- `main`: 어플리케이션 진입점. 더미 윈도우 생성, 시스템 트레이 아이콘 등록, 글로벌 훅 설치, 그리고 이벤트 루프 실행 순서로 동작.

## 📦 빌드 및 실행

### 요구 사항
* [Rust toolchain](https://rustup.rs/) (1.70 이상 권장)

### 소스 빌드
```cmd
cargo build --release
```

빌드가 완료되면 `target/release/winhanshift.exe`에 최적화된 실행 파일이 생성됩니다.

### 실행 방법
생성된 `winhanshift.exe` 파일을 그냥 더블클릭하여 실행하면 즉시 트레이에 아이콘이 나타나며 작동을 시작합니다. 
> 💡 부팅 시 자동으로 실행되게 하려면 윈도우 탐색기에서 `shell:startup` (시작프로그램 폴더)을 열고, 거기에 이 실행 파일의 바로 가기를 만들어 두시면 됩니다.
