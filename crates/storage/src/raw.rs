use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use crate::error::StorageError;
use serde::Deserialize;
use serde_json;

pub fn write_atomic_json<R: std::io::Read>(
    path: &Path,
    mut reader: R,
) -> Result<(), StorageError> {
    let tmp = path.with_extension("tmp");

    {
        let file = File::create(&tmp)?;
        let mut writer = BufWriter::new(file);
        std::io::copy(&mut reader, &mut writer)?;
        writer.flush()?;
        writer.get_ref().sync_all()?;
    }

    {
        let file = File::open(&tmp)?;
        let mut de = serde_json::Deserializer::from_reader(file);

        serde_json::Value::deserialize(&mut de)
            .map_err(|_| StorageError::InvalidJson)?;

        
    }

    std::fs::rename(tmp, path)?;
    Ok(())
}
