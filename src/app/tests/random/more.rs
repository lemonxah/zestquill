use super::*;
use quill_book::points::Stand;

fn has_word(rig: &Rig, text: &str) -> bool {
    let all = typed(rig.book());
    let all: BTreeSet<String> = all.values().flat_map(|own| marks(own)).collect();
    marks(text).is_subset(&all)
}

impl Walk {
    fn thought(&mut self) -> Option<(u32, String)> {
        let thoughts = self.rig.book().thoughts.iter();
        let all: Vec<(u32, String)> = thoughts.map(|own| (own.id, own.text.clone())).collect();
        self.pick(&all)
    }

    pub fn use_thought(&mut self) -> Option<May> {
        let (id, text) = self.thought()?;
        let command = self.pick(&[
            Command::ThoughtToPoint(id),
            Command::ThoughtToCard(id),
            Command::ThoughtToNote(id, Kind::Place),
        ])?;
        self.rig.follow(command);
        if !has_word(&self.rig, &text) {
            self.fail(&format!("the idea {text:?} is lost"));
        }
        Some(May::change(&[&format!("thought {id}")]))
    }

    pub fn drop_thought(&mut self) -> Option<May> {
        let (id, _) = self.thought()?;
        self.rig.follow(Command::RemoveThought(id));
        Some(May::change(&[&format!("thought {id}")]))
    }

    pub fn shape_chapter(&mut self) -> Option<May> {
        let id = self.chapter()?;
        let command = self.pick(&[Command::PlainChapter(id), Command::OutChapter(id)])?;
        self.rig.follow(command);
        Some(May::default())
    }

    pub fn plan(&mut self) -> Option<May> {
        let command = self.pick(&[Command::PlanChapters, Command::FollowPlan])?;
        self.rig.follow(command);
        Some(May::default())
    }

    pub fn join_point(&mut self) -> Option<May> {
        let id = self.point()?;
        let point = self.rig.book().point(id)?;
        let text = point.text.clone();
        self.rig.follow(Command::JoinPoint(id));
        if !has_word(&self.rig, &text) {
            self.fail(&format!("the point {text:?} is lost"));
        }
        Some(May::change(&["point "]))
    }

    pub fn stand_point(&mut self) -> Option<May> {
        let id = self.point()?;
        self.rig.follow(Command::StandPoint(id, Stand::Written));
        Some(May::default())
    }

    pub fn move_pin(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.follow(Command::PinToEnd(id));
        Some(May::default())
    }

    pub fn empty_pad(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.follow(Command::OpenPad(id));
        let text = self.rig.book().pad(id)?.text.clone();
        self.rig.follow(Command::EmptyPad(id));
        let is_kept = self.one(2) == Some(0);
        if is_kept {
            self.rig.follow(Command::UndoPad(id));
            let now = &self.rig.book().pad(id)?.text;
            if *now != text {
                self.fail(&format!("the pad {id} had {text:?} and has {now:?}"));
            }
        }
        Some(May::quiet(&[&format!("pad {id} text")]))
    }

    pub fn undo_pad(&mut self) -> Option<May> {
        let id = self.pad()?;
        self.rig.follow(Command::OpenPad(id));
        let depth = self.rig.project().depth();
        self.rig.follow(Command::UndoPad(id));
        if self.rig.project().depth() < depth {
            self.rig.follow(Command::Redo);
            return Some(May::default());
        }
        Some(May::quiet(&[&format!("pad {id} ")]))
    }

    pub fn drop_chat(&mut self) -> Option<May> {
        self.listen();
        if self.asked.is_some() || !self.rig.app.seat().is_idle() {
            return None;
        }
        let all: Vec<u32> = self.rig.book().chats.iter().map(|own| own.id).collect();
        let id = self.pick(&all)?;
        self.rig.talk();
        self.rig.tell(own(Own::Chat(Some(id))));
        self.rig.tell(own(Own::RemoveChat));
        self.rig.tell(own(Own::Tab(Tab::Story)));
        Some(May::change(&[&format!("chat {id} ")]))
    }

    pub fn restore(&mut self) -> Option<May> {
        if self.one(6) != Some(0) {
            return None;
        }
        self.rig.settle();
        self.rig.follow(Command::Versions);
        let mut count = 0;
        for _ in 0..50 {
            self.rig.hear();
            if let Some(Popup::Versions(Some(versions))) = &self.rig.app.popup {
                count = versions.len();
                break;
            }
        }
        let place = self.one(count)?;
        let before = in_text(self.rig.book());
        let mut touched: Vec<u32> = self.rig.book().pieces.iter().map(|own| own.id).collect();
        self.rig.follow(Command::Restore(place));
        self.rig.settle();
        let after = in_text(self.rig.book());
        touched.extend(self.rig.book().pieces.iter().map(|own| own.id));
        Some(May {
            lost: before.difference(&after).cloned().collect(),
            stays: vec!["pad ", "chat "],
            ..May::change(&[
                TEXT, "title ", "leaf ", "idea ", "point ", "thought ", "card ", "note ", "link ",
            ])
            .at(touched)
        })
    }
}
