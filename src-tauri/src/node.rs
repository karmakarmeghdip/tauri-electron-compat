pub fn init() -> Result<(), Box<dyn std::error::Error>> {
    let nodejs = edon::Nodejs::load_default(edon::auto_resolve_libnode()?)?;
    nodejs.import("../src-node/index.ts")?;
    Ok(())
}
