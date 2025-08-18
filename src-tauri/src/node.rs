pub struct Runtime {
    pub node: edon::Nodejs,
}

impl Runtime {
    pub fn init() -> Result<Self, Box<dyn std::error::Error>> {
        let nodejs = edon::Nodejs::load_default(edon::auto_resolve_libnode()?)?;

        nodejs.napi_module_register("bridge", |e, obj| Ok(e.create_object()?))?;

        nodejs.import("../src-node/index.ts")?;
        Ok(Runtime { node: nodejs })
    }

    pub fn handle(&self, id: u32, payload: &str) -> Result<(), edon::Error> {
        self.node.eval(
            format!("if(globalThis.handleEvt) globalThis.handleEvt({id}, \"{payload}\");"),
            |_, _| {},
        )
    }
}
