use worker::*;

#[durable_object]
pub struct Chatroom {
    env: Env, // access `Env` across requests, use inside `fetch`
}

impl DurableObject for Chatroom {
    fn new(_state: State, env: Env) -> Self {
        Self { env }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        // do some work when a worker makes a request to this DO
        let router = Router::new();

        router
            .get("/status", |_req, _ctx| Response::ok("OK"))
            .get("/alloc", |_req, _ctx| {
                let size = 2024 * 1024 * 1024;

                let mut vec: Vec<u8> = vec![0; size];
                std::hint::black_box(&mut vec);

                Response::ok(format!("Allocated {} bytes", size))
            })
            .run(req, self.env.clone())
            .await
    }
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let namespace = env.durable_object("CHATROOM")?;
    let stub = namespace.id_from_name("A")?.get_stub()?;
    stub.fetch_with_request(req).await
}
