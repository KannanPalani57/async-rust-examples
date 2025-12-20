use std::thread;
use std::time::{Duration, Instant};
use std::pin::Pin;
use std::task::{ Context, Poll};

struct Delay {
    when: Instant,
    polled: u32
}


impl Delay {
    fn new(duration: Duration) -> Delay{
        Delay {
            when: Instant::now() + duration,
            polled: 0
        }
    }
}


impl Future for Delay {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.polled += 1;        
        if Instant::now() >= self.when {
                        println!("Polled {} times!", self.polled);

            Poll::Ready(())
        } else {
            // Register the current task to be woken up when the delay is over
            let waker = cx.waker().clone();
            let when = self.when;

            thread::spawn(move || {
                let now = Instant::now();
                if now < when {
                    thread::sleep(when - now);
                }
                waker.wake();
            });

            Poll::Pending
        }

    }
}



// async fn slow_request(number: u32, ms: u64) {
//     println!("Starting request {} with {} ms delay", number, ms);
//     tokio::time::sleep(tokio::time::Duration::from_millis(ms)).await;
//     println!("Finished request {}", number);
// }

async fn slow_request(number: u32, ms: u64) {
    Delay::new(Duration::from_millis(ms)).await;
    println!("Response {} received!", number);
}


#[tokio::main(flavor = "current_thread")] // running multiple tasks on the same thread
async fn main() {
    // let start: tokio::time::Instant = tokio::time::Instant::now();

    // let t1 = tokio::spawn(async {
    //     slow_request(1, 4000).await;
    // });
    // let t2 = tokio::spawn(async {
    //     slow_request(2, 2000).await;
    // });
    // let t3 = tokio::spawn(async {
    //     slow_request(3, 3000).await;
    // });

    // let t4 = tokio::spawn(async {
    //     slow_request(4, 1000).await;
    // });

    // tokio::join!(t1, t2, t3, t4);

    
    let start: Instant = Instant::now();
    slow_request(1, 4000).await;
    println!("Finished in {} ms", start.elapsed().as_millis());


}
