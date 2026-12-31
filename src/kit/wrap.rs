use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hearing {
    Pass,
    Keep,
    LetGo,
}

pub struct Heard<'a, 'b, Message> {
    pub event: &'a Event,
    pub bounds: Rectangle,
    pub cursor: mouse::Cursor,
    pub shell: &'a mut Shell<'b, Message>,
}

pub trait Care<Message> {
    type State: Default + 'static;

    fn hear(&self, state: &mut Self::State, heard: Heard<'_, '_, Message>) -> Hearing;

    fn end(&self, _heard: Heard<'_, '_, Message>) {}

    fn paint(
        &self,
        _state: &Self::State,
        _renderer: &mut iced::Renderer,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) {
    }

    fn pointer(&self, _state: &Self::State, _is_over: bool) -> Option<mouse::Interaction> {
        None
    }
}

struct Wrap<'a, Message, C> {
    content: Element<'a, Message>,
    care: C,
}

pub fn wrap<'a, Message: 'a, C: Care<Message> + 'a>(
    content: impl Into<Element<'a, Message>>,
    care: C,
) -> Element<'a, Message> {
    Element::new(Wrap {
        content: content.into(),
        care,
    })
}

impl<Message, C: Care<Message>> Widget<Message, iced::Theme, iced::Renderer>
    for Wrap<'_, Message, C>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<(C::State,)>()
    }

    fn state(&self) -> tree::State {
        tree::State::new((C::State::default(),))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = &mut tree.state.downcast_mut::<(C::State,)>().0;
        let heard = Heard {
            event,
            bounds,
            cursor,
            shell,
        };
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let (inner, over) = match self.care.hear(state, heard) {
            Hearing::Keep => return,
            Hearing::Pass => (event, cursor),
            Hearing::LetGo => (&release, mouse::Cursor::Unavailable),
        };
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            inner,
            layout,
            over,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        self.care.end(Heard {
            event,
            bounds,
            cursor,
            shell,
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = &tree.state.downcast_ref::<(C::State,)>().0;
        let is_over = cursor.is_over(layout.bounds());
        self.care.pointer(state, is_over).unwrap_or_else(|| {
            let content = self.content.as_widget();
            content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
        })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (inside, content) = (&tree.children[0], self.content.as_widget());
        content.draw(inside, renderer, theme, style, layout, cursor, viewport);
        let state = &tree.state.downcast_ref::<(C::State,)>().0;
        self.care.paint(state, renderer, layout.bounds(), cursor);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        let (inside, content) = (&mut tree.children[0], self.content.as_widget_mut());
        content.overlay(inside, layout, renderer, viewport, translation)
    }
}
