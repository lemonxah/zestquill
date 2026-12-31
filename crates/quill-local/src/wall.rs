use quill_book::Book;

pub const WALLED: &str = "This book stays on this computer. Only a local model can be asked.";
pub const LOCAL: &str = "This stays on this computer. Only a local model can be asked.";

#[derive(Debug)]
pub struct Pass(());

pub fn pass(book: &Book, is_local: bool) -> Result<Pass, String> {
    match (book.is_private, is_local) {
        (true, _) => Err(WALLED.into()),
        (false, true) => Err(LOCAL.into()),
        (false, false) => Ok(Pass(())),
    }
}

pub fn pass_for_accounts(book: Option<&Book>) -> Result<Pass, String> {
    book.map_or(Ok(Pass(())), |book| pass(book, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_book_that_may_leave_gets_a_pass() {
        let mut book = Book::new("a");
        assert!(pass(&book, false).is_ok());
        assert_eq!(pass(&book, true).unwrap_err(), LOCAL);
        assert!(pass_for_accounts(None).is_ok() && pass_for_accounts(Some(&book)).is_ok());
        book.is_private = true;
        assert_eq!(pass(&book, false).unwrap_err(), WALLED);
        assert_eq!(pass_for_accounts(Some(&book)).unwrap_err(), WALLED);
    }
}
