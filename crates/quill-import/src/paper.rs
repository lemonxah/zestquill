use crate::letters::clean;

const DEEPEST: u8 = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub level: u8,
    pub is_item: bool,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paper {
    pub blocks: Vec<Block>,
}

#[derive(Default)]
struct Table {
    heads: Vec<String>,
    row: Vec<String>,
    count: usize,
}

#[derive(Default)]
pub struct Writer {
    paper: Paper,
    text: String,
    level: u8,
    is_item: bool,
    tables: Vec<Table>,
}

fn told(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Paper {
    pub fn length(&self) -> usize {
        self.blocks.iter().map(|block| block.text.len() + 2).sum()
    }

    pub fn page(&self) -> String {
        let mut page = String::new();
        let mut was_item = false;
        for block in &self.blocks {
            if !page.is_empty() {
                page.push_str(if was_item && block.is_item {
                    "\n"
                } else {
                    "\n\n"
                });
            }
            if block.level > 0 {
                page.push_str(&"#".repeat(usize::from(block.level)));
                page.push(' ');
            } else if block.is_item {
                page.push_str("- ");
            }
            page.push_str(&block.text);
            was_item = block.is_item;
        }
        page
    }
}

impl Writer {
    pub fn text(&mut self, text: &str) {
        self.text.push_str(text);
    }

    pub fn head(&mut self, level: u8) {
        self.end();
        self.level = level.min(DEEPEST);
    }

    pub fn item(&mut self) {
        self.end();
        self.is_item = true;
    }

    fn put(&mut self, level: u8, is_item: bool, text: String) {
        if text.chars().any(char::is_alphanumeric) {
            self.paper.blocks.push(Block {
                level,
                is_item: is_item && level == 0,
                text,
            });
        }
    }

    pub fn end(&mut self) {
        let text = clean(&std::mem::take(&mut self.text));
        if !self.tables.is_empty() {
            self.text = text;
            if !self.text.is_empty() && !self.text.ends_with([' ', '\n']) {
                self.text.push(' ');
            }
            return;
        }
        let (level, is_item) = (self.level, self.is_item);
        for line in text.split('\n').map(told) {
            self.put(level, is_item, line);
        }
        if !text.trim().is_empty() {
            (self.level, self.is_item) = (0, false);
        }
    }

    pub fn table(&mut self) {
        if self.tables.is_empty() {
            self.end();
        }
        self.tables.push(Table::default());
    }

    pub fn cell(&mut self) {
        if self.tables.len() != 1 {
            self.end();
            return;
        }
        let text = told(&std::mem::take(&mut self.text));
        if let Some(table) = self.tables.last_mut() {
            table.row.push(text);
        }
    }

    pub fn row(&mut self) {
        if self.tables.len() != 1 {
            return;
        }
        let Some(table) = self.tables.last_mut() else {
            return;
        };
        let row = std::mem::take(&mut table.row);
        table.count += 1;
        let is_bare = |cell: &String| {
            !cell.is_empty()
                && cell.len() < 40
                && !cell.contains(|letter: char| letter.is_numeric())
        };
        if table.count == 1 && row.len() > 1 && row.iter().all(is_bare) {
            table.heads = row;
            return;
        }
        let heads = table.heads.iter().map(String::as_str);
        let heads = heads.chain(std::iter::repeat(""));
        let cells = row.iter().zip(heads).filter(|(cell, _)| !cell.is_empty());
        let cells = cells.map(|(cell, head)| match head {
            "" => cell.clone(),
            head => format!("{head}: {cell}"),
        });
        let text = cells.collect::<Vec<_>>().join("; ");
        self.put(0, false, text);
    }

    pub fn end_table(&mut self) {
        if self.tables.len() == 1 {
            if self.tables[0].count == 1 && !self.tables[0].heads.is_empty() {
                let heads = self.tables[0].heads.join("; ");
                self.put(0, false, heads);
            }
            self.text.clear();
        }
        self.tables.pop();
    }

    pub fn finish(mut self) -> Paper {
        self.tables.clear();
        self.end();
        self.paper
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_has_headings_paragraphs_and_lists() {
        let mut writer = Writer::default();
        writer.head(2);
        writer.text("The  Marsh");
        writer.end();
        writer.text("It is wet.");
        writer.end();
        for name in ["Ilse", "Corin"] {
            writer.item();
            writer.text(name);
            writer.end();
        }
        writer.text(" \n ");
        let page = writer.finish().page();
        assert_eq!(page, "## The Marsh\n\nIt is wet.\n\n- Ilse\n- Corin");
    }

    #[test]
    fn a_table_becomes_lines_with_the_names_of_its_columns() {
        let mut writer = Writer::default();
        writer.table();
        for row in [["Name", "Age"], ["Ilse", "34"], ["Corin", ""]] {
            for cell in row {
                writer.text(cell);
                writer.end();
                writer.cell();
            }
            writer.row();
        }
        writer.end_table();
        assert_eq!(writer.finish().page(), "Name: Ilse; Age: 34\n\nName: Corin");
    }
}
