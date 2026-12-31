use super::Form;
use crate::wish::Script;
use crate::words;

struct Style<'a> {
    id: &'a str,
    name: &'a str,
    base: &'a str,
    next: &'a str,
    paragraph: String,
    letters: String,
}

fn spacing(before: u32, after: u32, line: u32) -> String {
    format!(
        "<w:spacing w:before=\"{before}\" w:after=\"{after}\" w:line=\"{line}\" w:lineRule=\"auto\"/>"
    )
}

fn size(half_points: u32) -> String {
    format!("<w:sz w:val=\"{half_points}\"/><w:szCs w:val=\"{half_points}\"/>")
}

fn list(form: Form) -> Vec<Style<'static>> {
    let is_submission = matches!(form, Form::Submission(_));
    let (line, indent) = if is_submission {
        (480, 720)
    } else {
        (312, 360)
    };
    let pick = |own: u32, plain: u32| if is_submission { own } else { plain };
    let centre = "<w:jc w:val=\"center\"/>";
    let first = if is_submission { indent } else { 0 };
    let style = |id, name, base, next, paragraph: String, letters: String| Style {
        id,
        name,
        base,
        next,
        paragraph,
        letters,
    };
    let keep = "<w:keepNext/>";
    let heading = spacing(pick(2880, 1440), pick(480, 480), pick(480, 300));
    vec![
        style(
            "BodyText",
            "Body Text",
            "Normal",
            "BodyText",
            format!("{}<w:ind w:firstLine=\"{indent}\"/>", spacing(0, 0, line)),
            String::new(),
        ),
        style(
            "FirstParagraph",
            "First Paragraph",
            "BodyText",
            "BodyText",
            format!("<w:ind w:firstLine=\"{first}\"/>"),
            String::new(),
        ),
        style(
            "Verse",
            "Verse",
            "Normal",
            "FirstParagraph",
            format!(
                "{}<w:ind w:left=\"{}\"/>",
                spacing(pick(240, 180), pick(240, 180), line),
                pick(1440, 720)
            ),
            String::new(),
        ),
        style(
            "SceneBreak",
            "Scene Break",
            "Normal",
            "FirstParagraph",
            format!(
                "{keep}{}{centre}",
                spacing(pick(0, 240), pick(0, 240), line)
            ),
            String::new(),
        ),
        style(
            "Title",
            "Title",
            "Normal",
            "Subtitle",
            format!(
                "{}{centre}",
                spacing(pick(3400, 2880), pick(0, 240), pick(480, 264))
            ),
            size(pick(24, 52)),
        ),
        style(
            "Subtitle",
            "Subtitle",
            "Normal",
            "Author",
            format!("{}{centre}", spacing(0, pick(0, 240), pick(480, 264))),
            size(pick(24, 28)),
        ),
        style(
            "Author",
            "Author",
            "Normal",
            "Normal",
            format!("{}{centre}", spacing(0, pick(0, 480), pick(480, 264))),
            size(pick(24, 26)),
        ),
        style(
            "Heading1",
            "heading 1",
            "Normal",
            "FirstParagraph",
            format!("{keep}{heading}{centre}<w:outlineLvl w:val=\"0\"/>"),
            size(pick(24, 32)),
        ),
        style(
            "FrontHeading",
            "Front Heading",
            "Normal",
            "BodyText",
            format!("{keep}<w:pageBreakBefore/>{heading}{centre}"),
            size(pick(24, 28)),
        ),
        style(
            "FrontMatter",
            "Front Matter",
            "Normal",
            "FrontMatter",
            spacing(0, 160, 276),
            String::new(),
        ),
        style(
            "FrontStart",
            "Front Start",
            "FrontMatter",
            "FrontMatter",
            "<w:pageBreakBefore/>".to_owned(),
            String::new(),
        ),
        style(
            "Contact",
            "Contact",
            "Normal",
            "Contact",
            spacing(0, 0, 240),
            String::new(),
        ),
        style(
            "TOC1",
            "toc 1",
            "Normal",
            "Normal",
            spacing(0, 80, 264),
            String::new(),
        ),
        style(
            "Header",
            "header",
            "Normal",
            "Header",
            "<w:jc w:val=\"right\"/>".to_owned(),
            String::new(),
        ),
        style(
            "Footer",
            "footer",
            "Normal",
            "Footer",
            centre.to_owned(),
            String::new(),
        ),
    ]
}

pub fn font(form: Form) -> &'static str {
    match form {
        Form::Submission(Script::Courier) => "Courier New",
        Form::Submission(Script::Times) => "Times New Roman",
        Form::Plain => "Georgia",
    }
}

pub fn write(form: Form, language: &str) -> String {
    let (font, tag) = (font(form), words::tag(language));
    let letters = if form == Form::Plain {
        size(22)
    } else {
        size(24)
    };
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
         <w:docDefaults><w:rPrDefault><w:rPr>\
         <w:rFonts w:ascii=\"{font}\" w:hAnsi=\"{font}\" w:eastAsia=\"{font}\" w:cs=\"{font}\"/>\
         {letters}<w:lang w:val=\"{tag}\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr>\
         <w:widowControl/></w:pPr></w:pPrDefault></w:docDefaults>\n\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\">\
         <w:name w:val=\"Normal\"/><w:qFormat/></w:style>\n"
    );
    for style in list(form) {
        let Style {
            id,
            name,
            base,
            next,
            paragraph,
            letters,
        } = style;
        out.push_str(&format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>\
             <w:basedOn w:val=\"{base}\"/><w:next w:val=\"{next}\"/><w:qFormat/>\
             <w:pPr>{paragraph}</w:pPr><w:rPr>{letters}</w:rPr></w:style>\n"
        ));
    }
    out.push_str("</w:styles>\n");
    out
}
