use std::sync::{mpsc ,Arc , Mutex};
use std::thread;

// Means store any closure function type in heap and dyn is used
// cause size is not known at compile time
// Send means safe to transfer across threads
// 'statis : data lives long enough , Prevents dangling references inside worker threads
type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    pub fn new(size : usize) -> Self {
        assert!(size > 0);

        let (sender , receiver) = mpsc::channel();
        // Need shared ownership across workers
        // Receiver isn't thread-safe for simultaneous access.
        // Only one worker should:
        // pop next task
        // Arc
        // └── Mutex
        //     └── Receiver
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self , f:F)
    where
        F: FnOnce() + Send + 'static
    {
        // Convert closure into boxed trait object
        let job = Box::new(f);
        // This is where send is sending into the queue
        self.sender
            .as_ref()
            .expect("ThreadPool has been shut down")
            .send(job)
            .unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        println!("Shutting down ThreadPool...");

        // Drop sender so workers stop receiving
        // converts Some(sender) to None
        drop(self.sender.take());

        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);

            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Self {
        let thread = thread::spawn(move || loop {
            // lock()
            // Acquire mutex.
            // Only ONE worker enters here
            
            // recv()
            // Blocks until:
            //     task available          
            //     OR          
            //     channel closed

            let message = receiver.lock().unwrap().recv();

            match message {
                Ok(job) => {
                    println!("Worker {} got a job", id);
                    job();
                }
                Err(_) => {
                    // Channel closed → shutdown signal
                    println!("Worker {} shutting down", id);
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}