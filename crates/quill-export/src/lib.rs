#[cfg(panic = "abort")]
compile_error!("quill-export needs panic = \"unwind\" to stop a layout");

mod book;
mod choice;
mod cover;
mod day;
mod docx;
mod epub;
mod html;
mod markdown;
mod note;
mod odt;
mod out;
mod pack;
mod pdf;
mod plain;
mod preview;
#[cfg(test)]
mod private;
#[cfg(test)]
mod samples;
mod text;
mod wish;
mod words;
mod work;
mod xml;

pub use book::{Block, Front, Look, Manuscript, Run, Sheet};
pub use choice::{Choice, Kept, Kind, Size};
pub use cover::{Cover, MOST_BYTES};
pub use note::Note;
pub use out::{Done, export, start};
pub use preview::{Pages, Picture, Sample, preview};
pub use wish::{Face, Format, Mark, Numbers, Paper, Script, Start, Trim, Wish};
pub use work::{Fault, Work};
