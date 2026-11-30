use crate::error::Result;

pub fn run(delete: bool, name: Option<String>) -> Result<()> {
    dbg!(delete, name);

    Ok(())
}
