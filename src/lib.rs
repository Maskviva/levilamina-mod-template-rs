//! hello-world — the levilamina-rs starter example.
//!
//! Demonstrates the full v0.1 surface: logging, event subscription (with
//! cancellation), a custom command, command execution, and scheduling.
//!
//! Deploy: copy `target/release/hello_world.dll` + `manifest.json` into
//! `<server>/plugins/../mods/hello-world/` (see repository README).

use levilamina::prelude::*;

struct HelloWorld {
    chat_listener: Option<Listener>,
}

impl LeviMod for HelloWorld {
    fn on_load(ctx: &ModContext) -> Result<Self> {
        ctx.logger().info("hello-world loaded (pure Rust!)");
        Ok(HelloWorld {
            chat_listener: None,
        })
    }

    fn on_enable(&mut self, ctx: &ModContext) -> Result<()> {
        let logger = ctx.logger();
        let server = ctx.server();
        logger.info("hello-world enabling...");
        // 1. Events: log every chat message; cancel messages containing "creeper".
        let chat_logger = logger;
        self.chat_listener =
            Some(
                server.subscribe_event("PlayerChatEvent", EventPriority::Normal, move |ev| {
                    chat_logger.info(&format!("[chat] {}", ev.snbt()));
                    if ev.snbt().contains("creeper") {
                        ev.cancel();
                        chat_logger.warn("censored a creeper mention");
                    }
                })?,
            );

        // 2. Custom command: /hello [name]
        server.register_command(
            "hello",
            "Say hello from Rust",
            CommandPermission::Any,
            move |inv| {
                let who = if inv.args.is_empty() {
                    inv.origin
                } else {
                    inv.args
                };
                inv.success(&format!("Hello, {who}! (from Rust, via levilamina-rs)"));
            },
        )?;

        // 3. Scheduling + command execution: broadcast once, 5 seconds from now.
        server.schedule_after(std::time::Duration::from_secs(5), move || {
            let server = Server::get();
            match server.execute_command("say Rust mod is alive!") {
                Ok(res) => logger.info(&format!("broadcast ok={} {}", res.success, res.output)),
                Err(e) => logger.error(&format!("broadcast failed: {e}")),
            }
        });

        logger.info("hello-world enabled — try /hello or chat something");
        Ok(())
    }

    fn on_disable(&mut self, ctx: &ModContext) -> Result<()> {
        self.chat_listener.take(); // RAII: unsubscribes
        ctx.logger().info("hello-world disabled");
        Ok(())
    }
}

levilamina::register_mod!(HelloWorld);
