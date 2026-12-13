//! App-specific authoring helpers. Every element mounts as a NativeView node. Only mixed
//! inline content (Markdown, SVG and native HTML controls) uses a trusted WebHtml leaf.
use maud::Markup;
use nativeview::{
    abi::NodeId,
    modules::web_html::WebHtml,
    tables::tables::TextContent,
    view::{ChildTarget, Modifier, MountCx, Node, View},
};
use nativeview_web_element::{WebElement, WebElementAttrs};
pub struct Element {
    tag: &'static str,
    classes: String,
    attrs: Vec<(String, String)>,
    body: Content,
}
enum Content {
    Empty,
    Text(String),
    Rich(Markup),
}
pub fn el(tag: &'static str, classes: impl Into<String>) -> Element {
    Element {
        tag,
        classes: classes.into(),
        attrs: vec![],
        body: Content::Empty,
    }
}
pub fn div(classes: impl Into<String>) -> Element {
    el("div", classes)
}
pub fn anchor(href: &str, classes: impl Into<String>) -> Element {
    let a = el("a", classes).attr("href", href);
    if href.starts_with("https://") {
        a.attr("target", "_blank")
            .attr("rel", "noopener noreferrer")
    } else {
        a
    }
}
impl Element {
    pub fn attr(mut self, key: &'static str, value: impl ToString) -> Self {
        self.attrs.push((key.to_owned(), value.to_string()));
        self
    }
    pub fn when(self, condition: bool, key: &'static str, value: &str) -> Self {
        if condition {
            self.attr(key, value)
        } else {
            self
        }
    }
    pub fn id(self, id: &str) -> Self {
        self.attr("id", id)
    }
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.body = Content::Text(value.into());
        self
    }
    pub fn rich(mut self, m: Markup) -> Self {
        self.body = Content::Rich(m);
        self
    }
    pub fn with(self, children: impl View + 'static) -> Node {
        Node::new().with(self).children(children)
    }
}
impl Modifier for Element {
    fn apply(self, cx: &mut MountCx<'_>, node: NodeId) {
        let attrs = (!self.attrs.is_empty()).then(|| WebElementAttrs::from_pairs(self.attrs));
        cx.tx
            .edit::<WebElement>(node)
            .tag(self.tag)
            .classes(&self.classes)
            .attrs(attrs.as_ref());
        match self.body {
            Content::Empty => {}
            Content::Text(value) => {
                cx.tx.edit::<TextContent>(node).text(&value);
            }
            Content::Rich(markup) => {
                cx.tx
                    .edit::<WebHtml>(node)
                    .tag(self.tag)
                    .html(&markup.into_string());
            }
        }
    }
}
impl View for Element {
    fn mount(self, cx: &mut MountCx<'_>, target: &mut ChildTarget<'_>) {
        Node::new().with(self).mount(cx, target)
    }
}
