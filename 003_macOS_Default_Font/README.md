# 261203) **[OpenMono: 오픈 소스 고정폭 글꼴](<https://news.hada.io/topic?id=38249&utm_source=discord&utm_medium=bot&utm_campaign=5116>)**
- **OpenMono**는 터미널과 편집기부터 앱, 웹, 그래픽까지 사용할 수 있는 무료 고정폭 글꼴로, Anomaly가 OpenCode를 위해 제작함  
- **Iosevka를 바탕으로** 점이 있는 숫자 `0`, 세리프가 있는 `i`와 `l` 등 글자 모양을 골랐으며, 기본 글자 폭을 Iosevka보다 넓게 잡음  
- **9가지 굵기와 5가지 너비**, 정자체와 이탤릭체로 총 90개 스타일을 제공하며, 각 스타일을 개별 TTF와 WOFF2 파일로 배포함  
- 입력 문자의 셀 수를 유지하는 **코드 합자 55개**와 선택형 대체 글자 4개를 지원하며, 6개 문자 범주와 기호를 포함한…

<hr />


# The default system font on modern macOS is San Francisco  
The default system font on modern macOS is San Francisco (SF Pro for general UI text and SF Mono for monospaced environments like code and terminals).
- https://developer.apple.com/fonts/

- `Microsoft Sans Serif`

## Key Default Fonts on macOS

- • SF Pro (SF Pro Text / SF Pro Display): The primary sans-serif UI typeface across macOS, supporting variable optical sizes and multiple weights.
- • SF Mono: The default monospaced font for coding, logs, and terminal/console interfaces.
- • New York: Apple's serif typeface used in editorial and reading contexts (such as Apple Books).

# 한글 쓸때 이거 쓰자
- • `Apple SD Gothic Neo`: The built-in Korean sans-serif system font used alongside San Francisco for Hangul text.

## Historical Shifts & Font Location

- • Earlier macOS versions: Before San Francisco became the standard starting with OS X El Capitan, macOS used Helvetica Neue (Yosemite) and Lucida Grande (earlier releases).
- • System font path: Built-in system fonts live in /System/Library/Fonts, and you can manage or reset them using the Font Book app.
- Are you looking for SF Mono or Nerd Font setup for a terminal or editor, or trying to fix a missing/garbled font display on macOS?

# 최신 macOS의 기본 시스템 글꼴은 샌프란시스코(SF Pro)로, 일반 UI 텍스트에 사용되며, 코드나 터미널 같은 고정폭 환경에서는 SF Mono가 사용됩니다.

## macOS의 기본 폰트 키

- • SF 프로(SF 프로 텍스트 / SF 프로 디스플레이): macOS 전반에서 주로 사용되는 산세리프 UI 서체로, 가변 광학 크기와 다양한 굵기를 지원합니다.
- • SF 단색: 코딩, 로그, 터미널/콘솔 인터페이스의 기본 고정폭 글꼴입니다.
- • 뉴욕: 애플 북스와 같은 편집 및 독서용 환경에서 사용되는 애플의 세리프 서체입니다.
- • 애플 SD 고딕 네오: 한글 텍스트에 샌프란시스코와 함께 사용되는 내장 한국어 산세리프 시스템 글꼴입니다.

## 역사적 변화와 글꼴 위치

- • 이전 macOS 버전: 샌프란시스코가 OS X 엘 캐피탄부터 표준이 되기 전까지, macOS는 헬베티카 노이에(요세미티)와 루시다 그란데(이전 버전)를 사용했습니다.
- • 시스템 글꼴 경로: 내장 시스템 글꼴은 /System/Library/Fonts에 위치하며, 폰트 북 앱을 통해 관리하거나 재설정할 수 있습니다.
터미널이나 에디터용 SF Mono 또는 Nerd 폰트 설정을 찾고 계시거나, macOS에서 누락되거나 깨진 폰트 표시 문제를 해결하려고 하시나요?

- https://en.wikipedia.org/wiki/Fonts_on_Macintosh

# 내 blog 폰트 바꾸다가 알게 됨.
- If you mean **built-in CSS/system fonts**, the closest alternatives to Hack Nerd Font are monospace programming fonts.

For your `markdown.css`, I'd recommend this fallback order:

| Font           | Similarity to Hack | Characteristics                       |
| -------------- | ------------------ | ------------------------------------- |
| Menlo          | High               | Clean, readable programming font      |
| Consolas       | High               | Windows programming font              |
| SFMono-Regular | High               | Apple's monospace font                |
| ui-monospace   | Depends on OS      | Uses the platform's default monospace |
| monospace      | Depends on OS      | Generic system fallback               |

## **1. Best choices by operating system**

- **Windows:** Consolas or Cascadia Mono.
- **macOS:** SF Mono or Menlo.
- **Linux:** DejaVu Sans Mono.

Cascadia Mono is particularly worth considering on Windows.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **2. Recommended CSS for your blog**

I would use this:

```css
code {
    font-family:
        'Hack Nerd Font',
        'Cascadia Mono',
        'Consolas',
        'SFMono-Regular',
        'Menlo',
        'DejaVu Sans Mono',
        monospace;
}
```

- This gives you good cross-platform fallbacks.

- **My recommendation:** If you want something close to Hack without downloading anything, try `Cascadia Mono` on Windows or `SF Mono` on macOS.

- One distinction: these fonts provide programming typography, but they don't include the additional Nerd Font icon glyphs.
