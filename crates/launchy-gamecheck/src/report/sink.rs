use super::{JsonLinesWriter, ReportEvent};
use crate::Result;
use std::fs::{File, OpenOptions};
use std::io::BufWriter;
use std::path::Path;

pub struct ReportSink {
    writer: JsonLinesWriter<BufWriter<File>>,
}

impl ReportSink {
    pub fn create(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self {
            writer: JsonLinesWriter::new(BufWriter::new(file)),
        })
    }

    pub fn write(&mut self, event: &ReportEvent) -> Result<()> {
        self.writer.write(event)
    }
}
