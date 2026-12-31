mod package;
pub mod pages;
#[cfg(test)]
mod tests;

use crate::book::Manuscript;
use crate::cover::Cover;
use crate::day;
use crate::pack::Pack;
use crate::wish::Wish;
use package::Package;
use pages::Leaves;

const STYLE: &str = include_str!("epub/style.css");
const CONTAINER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
    <container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
    <rootfiles>\n<rootfile full-path=\"EPUB/package.opf\" \
    media-type=\"application/oebps-package+xml\"/>\n</rootfiles>\n</container>\n";

pub fn write(book: &Manuscript, wish: &Wish, cover: Option<&Cover>) -> std::io::Result<Vec<u8>> {
    let leaves = Leaves::new(book, wish);
    let changed = day::now();
    let package = Package {
        book,
        wish,
        leaves: &leaves,
        cover,
        changed: &changed,
    };
    let mut pack = Pack::new("application/epub+zip")?;
    pack.add("META-INF/container.xml", CONTAINER)?;
    pack.add("EPUB/package.opf", &package.package())?;
    pack.add("EPUB/contents.xhtml", &package.contents())?;
    pack.add("EPUB/toc.ncx", &package.old_contents())?;
    pack.add("EPUB/style.css", STYLE)?;
    if let Some(cover) = cover {
        pack.add_picture(&format!("EPUB/{}", cover.kind.file()), &cover.data)?;
    }
    for leaf in &leaves.all {
        pack.add(&format!("EPUB/{}", leaf.file), &leaf.text)?;
    }
    pack.end()
}
