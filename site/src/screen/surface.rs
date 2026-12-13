//! Hosts adapt layout, input and rich media. Routing and page composition are common.
use super::{Page, Route, Section};
use crate::{activity::Activity, catalog::Catalog};
use nativeview_view::AnyView;

pub struct Portfolio {
    pub catalog: Catalog,
    pub activity: Activity,
}
impl Portfolio {
    pub fn embedded() -> anyhow::Result<Self> {
        let catalog = Catalog::embedded()?;
        let activity = Activity::embedded(&catalog)?;
        Ok(Self { catalog, activity })
    }
    pub fn view(&self, route: Route, host: &impl Host) -> AnyView {
        let page = self.catalog.page(route);
        let sections = page
            .sections
            .iter()
            .map(|section| host.section(self, section))
            .collect();
        host.frame(&page, sections)
    }
}
pub trait Host {
    fn section(&self, app: &Portfolio, section: &Section<'_>) -> AnyView;
    fn frame(&self, page: &Page<'_>, sections: Vec<AnyView>) -> AnyView;
}
