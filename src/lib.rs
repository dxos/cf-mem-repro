use std::cell::{Cell, RefCell};

use worker::*;

#[durable_object]
pub struct Chatroom {
    state: State,
    env: Env, // access `Env` across requests, use inside `fetch`
}

impl DurableObject for Chatroom {
    fn new(state: State, env: Env) -> Self {
        Self { state: state, env }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        // do some work when a worker makes a request to this DO
        let router = Router::new();

        router
            .get("/status", |_req, ctx| Response::ok("OK"))
            .get("/alloc", |_req, ctx| {
                let size = 1024 * 1024 * 1024;

                let mut vec: Vec<u8> = Vec::with_capacity(size);
                vec.fill(0);
                std::hint::black_box(&vec[size - 1]);

                Response::ok(format!("Allocated {} bytes", size))
            })
            .run(req, self.env.clone())
            .await
    }
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, ctx: Context) -> Result<Response> {
    let namespace = env.durable_object("CHATROOM")?;
    let stub = namespace.id_from_name("A")?.get_stub()?;
    // `fetch_with_str` requires a valid Url to make request to DO. But we can make one up!
    stub.fetch_with_request(req).await
}
