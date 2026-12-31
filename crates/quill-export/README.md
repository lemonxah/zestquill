# quill-export

Writes a book of `quill-book` into one file. It has no window, uses no network and starts no other program.

## Formats

| `Format` | File | Use |
| --- | --- | --- |
| `Epub` | `.epub` | EPUB 3 for reading programs, e-readers, KDP and Send to Kindle |
| `Print` | `.pdf` | Inside of a printed book: 5 x 8, 5.25 x 8, 5.5 x 8.5, 6 x 9 inch, A5 or an own size, mirrored pages, embedded fonts |
| `Screen` | `.pdf` | The same pages with cover and links, equal margins on both sides |
| `Submission` | `.pdf` | Standard manuscript format for agents and publishers |
| `Word` | `.docx` | Plain form with styles for further work |
| `WordSubmission` | `.docx` | Standard manuscript format |
| `OpenDocument` | `.odt` | Plain form with styles for further work |
| `Html` | `.html` | One page with everything in it |
| `Markdown` | `.md` | CommonMark |
| `Text` | `.txt` | Text without looks |

## Use

```rust
let manuscript = book.manuscript(Some(&folder));
let wish = Wish::new(Format::Epub);
let work = quill_export::start(manuscript, wish, path, |done| match done {
    Ok(done) => println!("{} {:?}", done.path.display(), done.pages),
    Err(fault) => println!("{fault}"),
});
work.part();
work.stop();
```

- `start` works on its own thread and calls the function at the end. `export` does the same work on the calling thread.
- `work.part()` is the finished part from 0 to 1. After `work.stop()` the function gets `Fault::Stopped`.
- The file is written beside its place and moved there when it is complete. A stopped or failed export leaves an older file as it was.
- `Done::notes` holds what the writer has to know: characters without a font, a cover with too few pixels, a number of pages that Amazon does not print.
- Stopping needs `panic = "unwind"`, which is the default. With `panic = "abort"` the crate does not compile.

`Wish` holds the choices:

| Field | Values | Used by |
| --- | --- | --- |
| `numbers` | none, `1`, `One`, `Chapter 1`, `Chapter One` | all |
| `start` | plain, small capitals, drop capital | EPUB, HTML, print and screen PDF, plain DOCX and ODT |
| `mark` | `* * *` or `❦` between scenes | all but submission, Markdown and text |
| `has_contents` | contents page | all but submission, Markdown and text. An EPUB always has the contents for the menu of the reader. |
| `contact` | name and address on the first page | submission |

Example files of an invented book:

```
cargo run -p quill-export --example samples -- FOLDER [COVER]
```

## What goes into the file

Only the front matter and the text of the chapters. Chats, ideas, notes, remarks, cards, other versions of a text and the name of the one who wrote a piece are not part of `Manuscript`. The tests in `src/private.rs` check this for every format.

The text of the writer is not changed. Control characters that no format can hold are left out, and paragraphs without any character are left out. All formats but `Text` keep italics, bold and small capitals.

## Rules for the text

- A chapter without a number and without text is a page with only its title. This serves for parts.
- A paragraph with line breaks whose lines have at most 64 characters is a verse. It is indented, not justified, and stands with space above and below. This serves for poems, addresses and signatures.
- A drop capital needs a letter at the start and a paragraph of some lines. Otherwise the first words are set in small capitals. DOCX and ODT always use small capitals.
- The submission forms leave out copyright, dedication, epigraph, contents and the page about the author.
- The words `Chapter`, `Contents` and `About the Author` exist in English, Afrikaans, Dutch, German, French, Spanish, Italian, Portuguese, Swedish, Danish, Norwegian, Finnish and Polish. Books in other languages get the English words. Numbers are spelled in English and Afrikaans up to ninety-nine, otherwise they are figures.
- The cover is in EPUB, HTML and the screen PDF. A printed book needs a cover file of its own, which this crate does not make.

## Print PDF

- The inner margin follows the table of KDP for the number of pages. The pages are laid out again when the first guess was wrong.
- Lines stand on a grid, so they meet on both sides of a sheet.
- Single lines of a paragraph at the foot or head of a page are avoided. For this a page can end up to two lines early. A verse of at most eight lines is not divided, so the page before it can end earlier.
- A chapter can end with a page of two or three lines.
- Blank pages and pages that begin a chapter have no running head.

Fonts: EB Garamond, Libertinus Serif, Source Serif 4; Courier Prime and Liberation Serif for the submission; Noto Emoji for emoji in one colour. All are under the SIL Open Font License 1.1, see `licences/` in the root of the repository. Characters that they do not have come from fonts of the computer that allow embedding.

## Sources of the rules

Read on 2026-12-31.

KDP, paperback:

- Trim sizes and margins: <https://kdp.amazon.com/en_US/help/topic/GVBQ3CMEQW3W2VL6>. Inner margin: 24 to 150 pages 0.375 in, 151 to 300 pages 0.5 in, 301 to 500 pages 0.625 in, 501 to 700 pages 0.75 in, 701 to 828 pages 0.875 in. Other margins at least 0.25 in without bleed.
- File: <https://kdp.amazon.com/en_US/help/topic/G201857950>. Embedded fonts, single pages, at least 24 pages, at most 650 MB, text of at least 7 pt.

Kindle:

- Formats for eBooks: <https://kdp.amazon.com/en_US/help/topic/G200634390>
- Cover: <https://kdp.amazon.com/en_US/help/topic/G200645690>. JPEG or TIFF, 1600 x 2560 pixels recommended, at least 625 x 1000, at most 10000 x 10000 and 50 MB. An EPUB holds a JPEG or PNG; the cover for the KDP form has to be uploaded there as JPEG or TIFF.
- Kindle Publishing Guidelines 2026.3: <https://kindlegen.s3.amazonaws.com/AmazonKindlePublishingGuidelines.pdf>. Followed: 4.2 cover image in the metadata and no cover page, 5.1 contents page near the beginning, 5.2 NCX, 5.3 landmarks, 9 less than 300 HTML files, 11.3 body text without own size, colour or font, sizes in em and percent, 11.3.6 drop capital.
- Send to Kindle: <https://www.amazon.com/sendtokindle>. The page answered with error 503. The search results for it name EPUB, PDF, DOCX, HTML and TXT among the formats and 200 MB as the limit of a file. This was not read on the page itself.

Standard manuscript format, William Shunn:

- <https://www.shunn.net/format/novel/> and <https://www.shunn.net/format/story/>. Margins of 1 inch, 12 pt, double spaced, first line indent of 0.5 inch, ragged right, contact at the top left of the first page, rounded number of words, `Surname / Title / page` at the top right, `#` between scenes, every chapter on a new page.

## Checks

- The tests write random books with quotes, dashes, accents, emoji, Chinese and Arabic letters and the special characters of typst, XML and Markdown, read the files again and compare text and looks. The pages of a PDF are compared with the text as well.
- The EPUB files are checked by an own test: container, package, spine, navigation, links, ids and allowed elements.
- EPUB files were checked with epubcheck 5.4.0: with a JPEG or PNG cover and without one, with and without a contents page, with every form of chapter numbers, in Arabic, Hebrew, Chinese and Japanese, with verses, parts without text, 900 chapters, 500,000 words, special characters in every field, unusual language tags, and 60 random books. It reports no errors and no warnings. The tests do not need epubcheck. To check a book: `java -jar epubcheck.jar book.epub`.
- DOCX and ODT files were opened with LibreOffice, not with Word. No file was tried on a Kindle, and none was uploaded to KDP.
