use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

pub struct Pack(ZipWriter<Cursor<Vec<u8>>>);

impl Pack {
    pub fn new(mime: &str) -> std::io::Result<Self> {
        let mut pack = Self(ZipWriter::new(Cursor::new(Vec::new())));
        if !mime.is_empty() {
            pack.put("mimetype", mime.as_bytes(), CompressionMethod::Stored)?;
        }
        Ok(pack)
    }

    fn put(&mut self, name: &str, data: &[u8], kind: CompressionMethod) -> std::io::Result<()> {
        let options = SimpleFileOptions::default()
            .compression_method(kind)
            .last_modified_time(DateTime::default());
        self.0.start_file(name, options)?;
        self.0.write_all(data)
    }

    pub fn add(&mut self, name: &str, text: &str) -> std::io::Result<()> {
        self.put(name, text.as_bytes(), CompressionMethod::Deflated)
    }

    pub fn add_picture(&mut self, name: &str, data: &[u8]) -> std::io::Result<()> {
        self.put(name, data, CompressionMethod::Stored)
    }

    pub fn end(self) -> std::io::Result<Vec<u8>> {
        Ok(self.0.finish()?.into_inner())
    }
}
