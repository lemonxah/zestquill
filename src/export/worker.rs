use iced::advanced::image::Handle;
use quill_export::{Fault, Manuscript, Pages, Sample, Wish, Work, preview};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Builder;

const STACK: usize = 32 << 20;

#[derive(Clone, Debug)]
pub enum News {
    Pages(u64, Arc<Pages>),
    Text(u64, String),
    Failed(u64, String),
    Drawn(u64, usize, (u32, u32), Handle),
}

pub enum Order {
    Draw {
        number: u64,
        pages: Arc<Pages>,
        places: Vec<usize>,
        size: (u32, u32),
    },
    Forget(Arc<Pages>),
}

pub fn lay(
    number: u64,
    (book, wish): (Manuscript, Wish),
    tell: impl Fn(News) + Clone + Send + 'static,
) -> Work {
    let work = Work::default();
    let (own, told) = (work.clone(), tell.clone());
    let job = move || {
        let news = match preview(&book, &wish, &own) {
            Ok(Sample::Pages(pages)) => News::Pages(number, Arc::new(pages)),
            Ok(Sample::Text(text)) => News::Text(number, text),
            Err(Fault::Stopped) => return,
            Err(fault) => News::Failed(number, fault.to_string()),
        };
        tell(news);
    };
    let thread = Builder::new().name("preview".into()).stack_size(STACK);
    if let Err(error) = thread.spawn(job) {
        told(News::Failed(number, error.to_string()));
    }
    work
}

fn draw(orders: &Receiver<Order>, tell: impl Fn(News)) {
    let mut next = orders.recv().ok();
    while let Some(order) = next.take() {
        match order {
            Order::Forget(pages) => drop(pages),
            Order::Draw {
                number,
                pages,
                places,
                size,
            } => {
                for place in places {
                    if let Some(own) = pages.picture(place, size) {
                        let handle = Handle::from_rgba(own.wide, own.high, own.data);
                        tell(News::Drawn(number, place, size, handle));
                    }
                    if let Some(newer) = orders.try_iter().last() {
                        next = Some(newer);
                        break;
                    }
                }
            }
        }
        next = next.or_else(|| orders.recv().ok());
    }
}

pub fn painter(tell: impl Fn(News) + Send + 'static) -> Sender<Order> {
    let (orders, heard) = channel();
    let thread = Builder::new().name("pages".into()).stack_size(STACK);
    let _ = thread.spawn(move || draw(&heard, tell));
    orders
}
