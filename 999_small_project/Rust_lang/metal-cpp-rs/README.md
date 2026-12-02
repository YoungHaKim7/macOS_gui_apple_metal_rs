# 오너쉽(Ownership) ‎`src/blocks.rs` 18줄
- The captured environment is a heap object holding the Rust closure, and every block referring to it owns one reference to it: the stack block ([`Block0`] / [`Block1`] / [`Block2`] value) while it lives, and every heap copy the runtime makes of it. `_Block_copy` is what escaping APIs call before they keep a block; the copy helper in the descriptor hands the copy a reference of its own, so one stack block can be copied any number of times and each copy disposes of exactly its own reference.
  - The closure runs when the last reference goes away: when the `Block` value is dropped uncopied just as when the final heap copy is released.
  -The copy and dispose helpers only move a reference count, so they do not depend on the closure's type: one static [`BlockDescriptor`] serves every block this module creates. The closure's destructor travels in the environment behind a type-erased function pointer ([`Env::free`]).

# Lifetimes and threads
- A block is a *stack* block: the pointer from `as_raw` is valid only while the `Block` value is alive and must not outlive the call it is passed in, unless the callee copies it. The closure must be safe for every thread the API may invoke the block on; like the blocks runtime, this module does not enforce that. Invoking one closure from several threads at once is a data race in its captured state
- 

## 오너쉽(Ownership) 
- 포착된 환경은 러스트 클로저를 담고 있는 힙 객체이며 해당 블록을 참조하는 모든 블록은 살아있는 동안 그 블록에 대한 하나의 참조를 가집니다: 스택 블록([`Block0`] / [`Block1`] / [`Block2`] 값) 그리고 런타임이 생성하는 모든 힙 복사본도 마찬가지입니다. `_Block_copy`는 이스케이핑 API가 블록을 유지하기 전에 호출하는 함수입니다. 디스크립터 내의 복사 헬퍼는 복사본에 자신만의 참조를 전달하기 때문에, 하나의 스택 블록을 몇 번이든 복사할 수 있으며 각 복사본은 정확히 자신만의 참조를 가지게 됩니다.
- 클로저는 마지막 참조가 사라질 때 실행됩니다: `Block` 값이 복사되지 않은 상태로 삭제되거나 마지막 힙 복사본이 해제될 때와 같습니다.
- copy와 dispose 헬퍼는 참조 카운트만 이동시키므로 클로저 타입에 의존하지 않습니다: 이 모듈이 생성하는 모든 블록에는 하나의 static [`BlockDescriptor`]가 제공됩니다. 클로저의 소멸자는 타입이 지워진 함수 포인터(`<Env::free`>) 뒤에 환경 내에서 이동합니다.

## 생명주기와 스레드
- 블록은 *스택* 블록입니다: `as_raw`에서 전달된 포인터는 `Block` 값이 살아있는 동안에만 유효하며, 피호출자가 복사하지 않는 한 전달된 호출이 종료되기 전까지 유지되어야 합니다. 클로저는 API가 호출할 수 있는 모든 스레드에서 안전해야 하지만, 블록 런타임과 마찬가지로 이 모듈은 이를 강제하지 않습니다. 여러 스레드에서 하나의 클로저를 동시에 호출하는 것은 캡처된 상태에서 데이터 레이스가 발생하는 것입니다
