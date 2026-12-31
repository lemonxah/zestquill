use super::items::Item;
use super::rows::Places;
use super::ways::Joint;
use super::{Column, Head, Order};
use crate::book::Book;

const LEAD: f32 = 20.0;
const MAIN: f32 = 158.0;
const SMALL: f32 = 46.0;
const ROOMY: f32 = 124.0;
const FEW: usize = 40;
const LEAST: f32 = 112.0;

#[derive(Clone, Copy, Debug)]
pub struct At {
    pub column: usize,
    pub x: f32,
}

struct Plan {
    head: Head,
    title: String,
    short: String,
    items: Vec<usize>,
}

impl Plan {
    fn new(head: Head, title: &str) -> Self {
        Self {
            head,
            title: title.into(),
            short: String::new(),
            items: Vec::new(),
        }
    }
}

fn told(book: &Book, items: &[Item]) -> Vec<Plan> {
    let numbers = book.numbers().into_iter();
    let heads = book.headings().into_iter().zip(numbers);
    let mut plans: Vec<Plan> = heads
        .map(|((id, title), number)| {
            let short = number.map(|number| number.to_string()).unwrap_or_default();
            let is_named = book.chapter(id).is_some_and(|own| !own.title.is_empty());
            let title = match number {
                Some(number) if is_named => format!("{number}. {title}"),
                _ => title,
            };
            Plan {
                short,
                ..Plan::new(Head::Chapter(id), &title)
            }
        })
        .collect();
    let mut before = Plan::new(Head::History, "Before the story");
    let mut rest = Plan::new(Head::Nowhere, "In no chapter");
    for (place, item) in items.iter().enumerate() {
        match item.chapter.and_then(|chapter| plans.get_mut(chapter)) {
            Some(own) => own.items.push(place),
            None if item.is_history => before.items.push(place),
            None => rest.items.push(place),
        }
    }
    if !before.items.is_empty() {
        plans.insert(0, before);
    }
    plans.push(rest);
    plans
}

fn happened(items: &[Item]) -> Vec<Plan> {
    let mut plans: Vec<Plan> = Vec::new();
    for (place, item) in items.iter().enumerate() {
        let is_planned = matches!(item.what, super::What::Point(_));
        let last = plans.last_mut();
        let last = last.filter(|own| {
            is_planned || !item.when.is_empty() && own.title.eq_ignore_ascii_case(&item.when)
        });
        match last {
            Some(own) => own.items.push(place),
            None => plans.push(Plan {
                items: vec![place],
                ..Plan::new(Head::When, &item.when)
            }),
        }
    }
    plans
}

struct Packer<'a> {
    places: &'a Places,
    joints: &'a [Joint],
    next: Vec<usize>,
}

impl Packer<'_> {
    fn put(&mut self, item: &Item) -> usize {
        let own = self.places.of(item);
        let (low, high) = (own.iter().min(), own.iter().max());
        let (low, high) = (low.map_or(0, |own| *own), high.map_or(0, |own| *own));
        let joints = self.joints.iter();
        let here = joints.filter(|joint| super::What::Event(joint.event) == item.what);
        let forks: Vec<&Joint> = here.collect();
        let joined = forks.iter().filter(|joint| !joint.is_start);
        let joined = joined.map(|joint| self.next[joint.own]).max();
        let slot = self.next[low..=high].iter().copied().max().max(joined);
        let slot = slot.unwrap_or(0);
        self.next[low..=high].fill(slot + 1);
        for joint in forks {
            self.next[joint.own] = self.next[joint.own].max(slot + 1);
        }
        slot
    }
}

pub fn slots(
    book: &Book,
    order: Order,
    items: &[Item],
    places: &Places,
    joints: &[Joint],
) -> (Vec<Column>, Vec<At>) {
    let plans = match order {
        Order::Told => told(book, items),
        Order::Happened => happened(items),
    };
    let small = if items.len() <= FEW { ROOMY } else { SMALL };
    let mut spots = vec![At { column: 0, x: 0.0 }; items.len()];
    let mut columns = Vec::with_capacity(plans.len());
    let mut from = 0.0;
    for (column, plan) in plans.into_iter().enumerate() {
        let mut packer = Packer {
            places,
            joints,
            next: vec![0; places.loose + 1],
        };
        let mut wides: Vec<f32> = Vec::new();
        let mut taken = Vec::with_capacity(plan.items.len());
        for (count, place) in plan.items.into_iter().enumerate() {
            let item = &items[place];
            let slot = if order == Order::Told {
                packer.put(item)
            } else {
                count
            };
            let wide = if item.is_main { MAIN } else { small };
            wides.resize(wides.len().max(slot + 1), 0.0);
            wides[slot] = wides[slot].max(wide);
            taken.push((place, slot));
        }
        for (place, slot) in taken {
            let x = from + LEAD + wides[..slot].iter().sum::<f32>();
            spots[place] = At { column, x };
        }
        let wide = wides.iter().sum::<f32>().max(LEAST);
        columns.push(Column {
            head: plan.head,
            title: plan.title,
            short: plan.short,
            from,
            wide,
        });
        from += wide;
    }
    (columns, spots)
}
