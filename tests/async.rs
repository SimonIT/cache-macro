use cache_macro_stable_rust::cache;
use lru_cache::LruCache;

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn block_on<F: Future>(future: F) -> F::Output {
    fn raw_waker() -> RawWaker {
        fn clone(_: *const ()) -> RawWaker {
            raw_waker()
        }

        fn wake(_: *const ()) {}
        fn wake_by_ref(_: *const ()) {}
        fn drop(_: *const ()) {}

        RawWaker::new(
            std::ptr::null(),
            &RawWakerVTable::new(clone, wake, wake_by_ref, drop),
        )
    }

    let waker = unsafe { Waker::from_raw(raw_waker()) };
    let mut cx = Context::from_waker(&waker);
    let mut future = Box::pin(future);

    loop {
        match Pin::as_mut(&mut future).poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => {}
        }
    }
}

#[test]
fn async_fn() {
    static CALL_COUNT: AtomicUsize = AtomicUsize::new(0);

    #[cache(LruCache : LruCache::new(20))]
    async fn cached(x: u32) -> u32 {
        CALL_COUNT.fetch_add(1, Ordering::SeqCst);
        x + 1
    }

    assert_eq!(block_on(cached(1)), 2);
    assert_eq!(block_on(cached(1)), 2);
    assert_eq!(CALL_COUNT.load(Ordering::SeqCst), 1);
}

fn assert_send<F: Send>(future: F) -> F {
    future
}

#[test]
fn async_fn_is_send() {
    #[cache(LruCache : LruCache::new(20))]
    async fn cached(x: u32) -> u32 {
        x + 1
    }

    assert_eq!(block_on(assert_send(cached(1))), 2);
}

#[test]
fn async_thread_local_fn() {
    static CALL_COUNT: AtomicUsize = AtomicUsize::new(0);

    #[cache(LruCache : LruCache::new(20))]
    #[cache_cfg(thread_local)]
    async fn cached(x: u32) -> u32 {
        CALL_COUNT.fetch_add(1, Ordering::SeqCst);
        x + 1
    }

    assert_eq!(block_on(cached(1)), 2);
    assert_eq!(block_on(cached(1)), 2);
    assert_eq!(CALL_COUNT.load(Ordering::SeqCst), 1);
}
