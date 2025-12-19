

async fn slow_request(number: u32, ms:  u64) {
    println!("Starting request {} with {} ms delay", number, ms);
    tokio::time::sleep(tokio::time::Duration::from_millis(ms)).await;
    println!("Finished request {}", number);
}

#[tokio::main(flavor = "current_thread")]  // running multiple tasks on the same thread
async fn main() {
    let start = tokio::time::Instant::now();


    let t1 = tokio::spawn(async {
        slow_request(1, 4000).await;
    });
    let t2 = tokio::spawn(async {
        slow_request(2, 2000).await;
    });
    let t3 = tokio::spawn(async {          
        slow_request(3, 3000).await;
    });

        let t3 = tokio::spawn(async {          
        slow_request(3, 1000).await;
    });

    tokio::join!(t1, t2, t3);

    println!("Finished in {} ms", start.elapsed().as_millis());

}
