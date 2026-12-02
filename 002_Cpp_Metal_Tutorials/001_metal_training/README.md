# metal (docs)
https://developer.apple.com/documentation/metal

# Solar AI의 학습 계획표

- Metal 4를 100일 동안 깊이 있게 공부하려면, 단순히 API를 훑는 수준이 아니라 명령 구조, 메모리/리소스 관리, 셰이더 컴파일, ML 연동, 프로파일링까지 실제 코드·샘플·디버깅 도구와 함께 익히는 과정이 필요합니다. 아래는 그 방향을 잡은 100일 공부 목표와 진행 과정입니다.

# 1. 100일 공부의 핵심 목표
100일 뒤에는 다음 정도를 스스로 설명·구현할 수 있는 수준을 목표로 잡는 것이 좋습니다.

Metal 4의 새로운 명령 구조와 명시적 메모리 관리 방식을 이해하고, 기존 Metal과 무엇이 달라졌는지 설명할 수 있다.
리소스 residency, 버퍼/텍스처 관리, CPU-GPU 동기화, 멀티스레드 명령 인코딩을 실제 프로젝트에서 다룰 수 있다.
셰이더 작성, 컴파일/링크, 파이프라인 구성, 렌더/컴퓨트 패스 흐름을 구현할 수 있다.
게임 엔진이나 필터/영상 처리 같은 실전 예제를 Metal 4 기반으로 만들고, Instruments 등 도구로 성능을 분석할 수 있다.
Metal 4의 ML 연동 가능성과 효율화 포인트를 이해하고, 자신의 프로젝트에 적용할 가설을 세울 수 있다.


## 2. 100일 공부 과정
## 1단계: 기초와 Metal 4의 변화 이해 (약 1~15일)

- Metal이 무엇인지, Apple 플랫폼에서 어떤 역할을 하는지 개요를 잡는다.
Metal 4의 핵심 변화, 특히 새로운 명령 구조와 리소스/메모리 관리 방식부터 먼저 확인한다.
공식 소개 영상과 개요 문서를 통해 큰 그림을 먼저 그린다.

중점 확인

Metal 4가 지원하는 기기 범위
명령 인코딩과 리소스 관리가 어떻게 달라졌는지
CPU 오버헤드 감소, 대규모 장면/메모리 관리 측면의 방향

## 2단계: Metal 4 핵심 API와 리소스 관리 (약 16~40일)

버퍼, 텍스처, 리소스 속성, 메모리 구성 같은 기본 요소를 다룬다.
Metal 4에서 강조되는 residency와 명시적 리소스 관리 개념을 코드로 익힌다.
명령 인코딩을 통일/효율화하는 방식을 샘플 수준으로 구현해 본다.

중점 확인

리소스 생성과 수명 관리
CPU와 GPU 사이 동기화 방식
메모리 구성과 성능 고려사항
대규모 리소스를 다루는 연습

## 3단계: 셰이더, 파이프라인, 렌더링/컴퓨트 (약 41~65일)

메탈 셰이딩 언어로 셰이더를 작성하고, 컴파일·링크·파이프라인 구성 흐름을 익힌다.
렌더 패스와 컴퓨트 패스의 차이, 각 단계에서 필요한 설정을 직접 구성해 본다.
간단한 3D 렌더링, 포스트이펙트, 영상 필터, 컴퓨트 기반 처리 등을 하나씩 만들어 본다.

중점 확인

셰이더 함수 구조와 파이프라인 상태 객체
입력/출력 리소스 연결
프레임 렌더링 루프와 자원 재사용
컴퓨트 커널 작성 및 실행

## 4단계: 실전 프로젝트와 최적화 (약 66~85일)

작은 게임 엔진 요소나 필터/렌더링 프로젝트를 Metal 4로 만들어 본다.
CPU 오버헤드를 줄이기 위한 명령 인코딩 정리, 리소스 관리 스케일업을 실제로 적용해 본다.
Instruments나 GPU 디버깅/프로파일링 도구를 써서 병목과 메모리 사용, 리소스 유지 상태를 확인한다.

중점 확인

프레임별 명령 구성 최소화
메모리/리소스 사용 패턴 점검
멀티스레드 인코딩과 동기화 주의점
성능 측정 전후 비교

## 5단계: 고급 주제와 Metal 4의 확장 (약 86~100일)

Metal 4의 ML 연동 가능성과 효율화 방향을 정리한다.
자신의 프로젝트나 관심 분야(렌더링, 컴퓨트, 영상, ML 전처리 등)에 Metal 4를 어떻게 적용할지 설계안을 만든다.
공부한 내용을 요약하고, 이후 계속할 학습 목록을 정리한다.

중점 확인

그래픽과 컴퓨트, ML을 함께 고려하는 관점
Metal 4에서 얻은 통찰을 실제 코드 구조로 바꾸는 방법
부족한 부분과 다음 심화 주제 정리


### 3. 공부 방식 추천

영상으로 큰 그림 → 문서로 정밀 확인 → 샘플로 구현 순서를 권합니다. Metal 4는 변화가 크기 때문에, 먼저 WWDC 발표로 방향성을 잡고, 이후 공식 문서와 샘플로 세부를 채우는 편이 좋습니다.
작은 예제를 자주 만드는 것이 중요합니다. 이론만 보면 명령 구조나 리소스 관리가 추상적으로 느껴지기 쉽습니다.
직접 실행 가능한 환경을 빨리 확보하는 것이 좋습니다. macOS 대상 Metal, 또는 metal-cpp를 통한 C++ 기반 연습, 혹은 Swift 기반 연습 중 자신이 다룰 언어/환경을 먼저 정해 두면 진도가 빨라집니다.
프로파일링과 디버깅 도구는 중간에 꼭 만져 보는 것이 좋습니다. Metal은 성능 민감도가 높은 API라서, 구현뿐 아니라 측정 방법을 함께 익혀야 합니다.


### 4. 공부 자료
- 아래는 Metal 4를 공부할 때 중심이 되는 자료들입니다. 특히 Metal 4를 처음 깊이 들어간다면, 공식 발표 영상 → 공식 문서/리소스 → 단계별 튜토리얼/샘플 순으로 보는 것이 자연스럽습니다.

- Discover Metal 4 - WWDC25Metal 4의 개요와 핵심 변화, 지원 기기, 명령 구조·리소스 관리 변화 등을 파악하기 좋은 공식 영상입니다. - https://developer.apple.com/videos/play/wwdc2025/205/

- Metal Overview - Apple DeveloperMetal의 역할, GPU 프로파일링/디버깅 도구, ML 연동, 명령 인코딩과 셰이더 컴파일 효율화 등 전체 방향을 확인할 수 있습니다. - https://developer.apple.com/metal/

- Metal 4 games - WWDC25게임 엔진 관점에서 Metal 4의 명령 인코딩 통일, 그래픽 리소스 관리 확대, 메모리 극대화 같은 실전적 변화를 이해하는 데 도움이 됩니다. - https://developer.apple.com/videos/play/wwdc2025/254/

- Getting Started with Metal 4 – Metal by ExampleMetal 4의 핵심 변화를 입문 관점에서 정리한 글로, 처음부터 어떤 부분을 봐야 하는지 감을 잡는 데 유용합니다. - https://metalbyexample.com/metal-4/

- Metal Lab — Learn Metal 4 APIMetal 4 API를 beginner-friendly하게 단계별로 익힐 수 있는 튜토리얼 사이트입니다. - https://metal-lab.dev/en/

- Metal by Tutorials (Kodeco)초급부터 고급까지 Metal 프로그래밍을 체계적으로 다루는 책/자료로, 렌더링 파이프라인, 조명, 텍스처, 최적화, 멀티스레드, 메모리 동기화 같은 주제를 포함합니다. - https://www.kodeco.com/books/metal-by-tutorials/v4.0

- Metal by Tutorials 자료 프로젝트 (GitHub)책과 함께 보는 실습 프로젝트·자료가 모여 있는 저장소입니다. - https://github.com/kodecocodes/met-materials

- MetalTutorial (GitHub)Metal Graphics/Compute API 기본과 metal-cpp 기반 C++ 연습을 다루는 튜토리얼 저장소입니다. - https://github.com/wmarti/MetalTutorial

- Metal | Apple Developer Documentation버퍼/텍스처 등 리소스 속성과 메모리 구성, API 세부 사항을 확인할 때 기준으로 삼는 공식 문서입니다. - https://developer.apple.com/documentation/metal

- Resources - Metal - Apple DeveloperMetal 학습에 활용할 수 있는 공식 리소스 모음으로, 샘플과 도구 방향을 함께 확인할 수 있습니다. - https://developer.apple.com/metal/resources/

- Metal 샘플 코드 및 AVCamFilter 관련 안내 (Apple Developer Forums)Metal과 AVFoundation 연동 같은 실전 예제, 입문용 샘플 코드 방향을 참고할 수 있습니다. - https://developer.apple.com/forums/thread/650601

# 5. 마무리 조언
- 100일 공부는 “모든 API를 외우는 것”보다 Metal 4가 왜 바뀌었는지, 그 변화가 실제 구현과 성능에 어떤 차이를 만드는지를 몸으로 익히는 데 초점을 두는 편이 좋습니다.처음에는 WWDC 영상으로 방향성을 잡고, Metal Lab이나 Metal by Example 같은 자료로 손에 익히고, 이후 Kodeco의 Metal by Tutorials나 공식 문서·샘플으로 깊이를 채우는 흐름이 무난합니다.마지막에는 작은 프로젝트 하나를 Metal 4로 완성하고, 프로파일링 결과까지 정리해 두면 공부 성과가 가장 선명하게 남습니다.

- 참고 출처

- Discover Metal 4 - WWDC25 - https://developer.apple.com/videos/play/wwdc2025/205/
- Metal Overview - Apple Developer - https://developer.apple.com/metal/
- Explore Metal 4 games - WWDC25 - https://developer.apple.com/videos/play/wwdc2025/254/
- Getting Started with Metal 4 – Metal by Example - https://metalbyexample.com/metal-4/
- Metal Lab — Learn Metal 4 API - https://metal-lab.dev/en/
- Metal by Tutorials | Kodeco - https://www.kodeco.com/books/metal-by-tutorials/v4.0
- GitHub - kodecocodes/met-materials - https://github.com/kodecocodes/met-materials
- GitHub - wmarti/MetalTutorial - https://github.com/wmarti/MetalTutorial
- Metal | Apple Developer Documentation - https://developer.apple.com/documentation/metal
- Resources - Metal - Apple Developer - https://developer.apple.com/metal/resources/
- Beginner Guides and Using Metal for the First Time | Apple Developer Forums - https://developer.apple.com/forums/thread/650601
