pub struct Runtime {
    pub node: edon::Nodejs,
}

impl Runtime {
    pub fn init() -> Result<Self, Box<dyn std::error::Error>> {
        let nodejs = edon::Nodejs::load_default(edon::auto_resolve_libnode()?)?;

        // nodejs.napi_module_register("bridge", |e, obj| Ok(e.create_object()?))?;

        nodejs.import("../src-node/index.ts")?;
        Ok(Runtime { node: nodejs })
    }

    pub fn handle(&self, id: u32, payload: &str) -> Result<(), edon::Error> {
        self.node.eval(
            format!("if(globalThis.handleEvt) globalThis.handleEvt({id}, \"{payload}\");"),
            |_, _| {},
        )
    }

    pub fn register_event_handler<F>(&self, handler: F)
    where
        F: Fn(&str) + 'static + Send,
    {
        println!("Registering event handler in Node.js context");
        self.node
            .exec(move |env| {
                println!("Setting up event handler in Node.js");
                let mut global = env.get_global()?;
                let cb = env.create_function_from_closure("emitEvt", move |c| {
                    let arg = c.get::<edon::napi::JsString>(0)?;
                    let payload = arg.into_utf8()?;
                    handler(payload.as_str()?);
                    Ok(())
                })?;
                global.set_property(env.create_string("emitEvt")?, cb)?;
                println!("Event handler registered in Node.js context");
                Ok(())
            })
            .unwrap();
    }
}
