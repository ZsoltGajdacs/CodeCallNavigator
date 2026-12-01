//! Public architecture query adapter for Boundaries.
use super::*;
use crate::engine_client::ArchitectureSupport;
use codecallnavigator::{
    architecture::style::{Connection, ConnectionKind, Mode, Report, Style},
    query::{ArchitectureBoundaryDetail, ArchitectureBoundarySelection, MAX_ARCHITECTURE_DETAIL},
};
use projection::architecture_boundaries::{
    self, Display, DisplayKind, Summary, TYPE_LINK_CLASSIFICATION,
};
use std::sync::atomic::Ordering;

#[derive(Deserialize)]
struct Overview {
    #[serde(flatten)]
    report: Report,
    total_evidence: usize,
}

#[derive(Deserialize)]
struct EvidencePage {
    evidence: Vec<Connection>,
    total_evidence: usize,
    more: bool,
}

impl GraphQueries {
    pub(crate) fn architecture<'a>(
        &'a self,
        mode: Mode,
        filter: &'a Filter,
        cancel: &'a AtomicBool,
    ) -> Result<ArchitectureQuery<'a>> {
        let support = match &self.backend {
            Backend::Cli(context) => context.architecture_support(cancel)?,
            Backend::Fixture(_) => ArchitectureSupport::Unavailable,
        };
        Ok(ArchitectureQuery {
            queries: self,
            mode,
            filter,
            support,
            cancel,
        })
    }
}

pub(crate) struct ArchitectureQuery<'a> {
    queries: &'a GraphQueries,
    mode: Mode,
    filter: &'a Filter,
    support: ArchitectureSupport,
    cancel: &'a AtomicBool,
}

impl<'ctx> ArchitectureQuery<'ctx> {
    fn report(&self) -> Result<Option<Overview>> {
        if matches!(self.support, ArchitectureSupport::Unavailable) {
            return Ok(None);
        }
        self.request(ArchitectureBoundarySelection::Overview)
            .map(Some)
    }

    fn summary(&self, report: Option<&Report>) -> Summary {
        let Some(report) = report else {
            return Summary::unavailable();
        };
        let mut summary = Summary::from_report(report);
        if let Some(style) = self.unsupported_style() {
            summary.message = format!(
                "{} requires a compatible CLI. Showing call boundaries.",
                style.label()
            );
        }
        summary
    }

    fn unsupported_style(&self) -> Option<Style> {
        match self.mode {
            Mode::Explicit { style } if !self.support.supports(style) => Some(style),
            _ => None,
        }
    }

    pub(super) fn overview(&self) -> Result<(Option<Report>, Summary)> {
        let report = self.report()?.map(|overview| overview.report);
        let summary = self.summary(report.as_ref());
        Ok((report, summary))
    }

    pub(super) fn canvas(
        &self,
        depth: Option<u32>,
    ) -> Result<(Option<projection::GraphView>, Option<Summary>)> {
        let overview = self.report()?;
        let summary = self.summary(overview.as_ref().map(|overview| &overview.report));
        let Some((overview, style)) = overview
            .as_ref()
            .and_then(|overview| overview.report.selected.map(|style| (overview, style)))
        else {
            return Ok((None, Some(summary)));
        };
        let links = self.type_links(overview)?;
        let mut view = architecture_boundaries::project(
            &self.queries.graph,
            &overview.report.groups,
            &links,
            Display {
                depth,
                filter: self.filter,
                style,
                kind: DisplayKind::Overview,
            },
        )?;
        view.message.clone_from(&summary.message);
        view.architecture_summary = Some(summary);
        Ok((Some(view), None))
    }

    fn type_links(&self, overview: &Overview) -> Result<Vec<Connection>> {
        if overview.report.groups.is_empty()
            || !self.filter.accepts_classification(TYPE_LINK_CLASSIFICATION)
        {
            return Ok(Vec::new());
        }
        let mut links = overview
            .report
            .evidence
            .iter()
            .filter(|item| item.kind != ConnectionKind::Call)
            .cloned()
            .collect::<Vec<_>>();
        let mut offset = overview.report.evidence.len();
        while offset < overview.total_evidence {
            ensure!(
                !self.cancel.load(Ordering::Acquire),
                "Architecture query cancelled"
            );
            let page: EvidencePage = self.request(ArchitectureBoundarySelection::Evidence {
                offset,
                limit: MAX_ARCHITECTURE_DETAIL,
            })?;
            let next = offset.saturating_add(page.evidence.len());
            ensure!(
                page.total_evidence == overview.total_evidence
                    && next <= page.total_evidence
                    && next > offset
                    && page.more == (next < page.total_evidence),
                "Architecture evidence returned inconsistent pagination at offset {offset}"
            );
            links.extend(
                page.evidence
                    .into_iter()
                    .filter(|item| item.kind != ConnectionKind::Call),
            );
            offset = next;
        }
        Ok(links)
    }

    pub(crate) fn preview(&self, group: &str, style: Style) -> Result<projection::GraphView> {
        let detail = self.group(group).detail(0, 5)?;
        let Some(group) = detail.group else {
            anyhow::bail!("This architecture group is unavailable in the analyzed graph");
        };
        let mut view = architecture_boundaries::project(
            &self.queries.graph,
            std::slice::from_ref(&group),
            &detail.evidence,
            Display {
                depth: None,
                filter: self.filter,
                style,
                kind: DisplayKind::Preview,
            },
        )?;
        view.omitted_nodes = detail.total_members.saturating_sub(group.members.len());
        view.omitted_edges = detail.total_evidence.saturating_sub(detail.evidence.len());
        Ok(view)
    }

    pub(crate) fn focus(
        &self,
        group: &str,
        request: &projection::Request,
        build_module_focus_all: bool,
    ) -> Result<projection::GraphView> {
        let overview = self.report()?;
        let Some((report, style, complete_group)) = overview.as_ref().and_then(|overview| {
            let report = &overview.report;
            let style = report.selected?;
            let group = report.groups.iter().find(|entry| entry.id == group)?;
            Some((report, style, group))
        }) else {
            return Ok(projection::GraphView {
                message: "This architecture group is unavailable in the analyzed graph.".into(),
                ..Default::default()
            });
        };
        let query = self.group(group);
        let page = query.focus_page(request.page)?;
        let detail = &page.detail;
        let links = query.type_links(&page, self.filter)?;
        let mut view = architecture_boundaries::project(
            &self.queries.graph,
            std::slice::from_ref(complete_group),
            &links,
            Display {
                depth: (style != Style::BuildModules || !build_module_focus_all)
                    .then_some(request.depth),
                filter: self.filter,
                style,
                kind: DisplayKind::Focus,
            },
        )?;
        view.pages = page.total_pages;
        view.message = format!(
            "{} · {} members · {} evidence connections",
            complete_group.label, detail.total_members, detail.total_evidence
        );
        let mut summary = Summary::for_group(report, detail.group.as_ref(), &detail.evidence);
        summary.message = view.message.clone();
        view.architecture_summary = Some(summary);
        Ok(view)
    }

    fn request<T: serde::de::DeserializeOwned>(
        &self,
        selection: ArchitectureBoundarySelection,
    ) -> Result<T> {
        let mode = if self.unsupported_style().is_some() {
            Mode::Calls
        } else {
            self.mode
        };
        let filter = (self.support.supports(Style::BuildModules)
            && matches!(
                mode,
                Mode::Auto
                    | Mode::Explicit {
                        style: Style::BuildModules
                    }
            ))
        .then(|| Filter {
            include_tests: self.filter.include_tests,
            include_generated: self.filter.include_generated,
            include_unavailable: self.filter.include_unavailable,
            ..Filter::default()
        });
        self.queries.semantic_result(
            Query::ArchitectureBoundaries {
                mode,
                selection,
                filter,
            },
            self.cancel,
        )
    }

    fn group<'a>(&'a self, id: &'a str) -> GroupQuery<'a, 'ctx> {
        GroupQuery {
            architecture: self,
            id,
        }
    }
}

struct GroupQuery<'a, 'ctx> {
    architecture: &'a ArchitectureQuery<'ctx>,
    id: &'a str,
}

struct FocusPage {
    detail: ArchitectureBoundaryDetail,
    index: usize,
    total_pages: usize,
}

impl GroupQuery<'_, '_> {
    fn detail(&self, offset: usize, limit: usize) -> Result<ArchitectureBoundaryDetail> {
        self.architecture
            .request(ArchitectureBoundarySelection::Detail {
                group: self.id.to_owned(),
                offset,
                limit,
            })
    }

    fn focus_page(&self, requested: usize) -> Result<FocusPage> {
        let limit = projection::boundaries::MEMBERS_PER_PAGE;
        let mut detail = self.detail(requested.saturating_mul(limit), limit)?;
        let total_pages = detail
            .total_evidence
            .max(detail.total_members)
            .div_ceil(limit)
            .max(1);
        let index = requested.min(total_pages - 1);
        if index != requested {
            detail = self.detail(index * limit, limit)?;
        }
        Ok(FocusPage {
            detail,
            index,
            total_pages,
        })
    }

    fn type_links(&self, page: &FocusPage, filter: &Filter) -> Result<Vec<Connection>> {
        if !filter.accepts_classification(TYPE_LINK_CLASSIFICATION) {
            return Ok(Vec::new());
        }
        let total = page.detail.total_evidence;
        let typed = |item: &Connection| item.kind != ConnectionKind::Call;
        if page.index == 0 && page.detail.evidence.len() == total {
            return Ok(page
                .detail
                .evidence
                .iter()
                .filter(|item| typed(item))
                .cloned()
                .collect());
        }

        let mut links = Vec::new();
        let mut offset = 0;
        while offset < total {
            ensure!(
                !self.architecture.cancel.load(Ordering::Acquire),
                "Architecture query cancelled"
            );
            let detail = self.detail(offset, MAX_ARCHITECTURE_DETAIL)?;
            let next = offset.saturating_add(detail.evidence.len());
            ensure!(
                detail.total_evidence == total && next > offset && next <= total,
                "Architecture group evidence returned inconsistency at offset {offset}"
            );
            links.extend(detail.evidence.into_iter().filter(typed));
            offset = next;
        }
        Ok(links)
    }
}
