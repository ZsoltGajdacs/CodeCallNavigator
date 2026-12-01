//! Fetch the complete catalog using the bounded CLI wire requests.
use super::*;
use crate::{
    connection_listing::{Card, Catalog},
    navigation::ViewMode,
};
use codecallnavigator::architecture::style::Mode;
use codecallnavigator::query::{
    EntryPointCatalog, EntryPointSelection, InvocationBoundaryCatalog, InvocationBoundarySelection,
    MAX_BOUNDARY_CATALOG_PAGE,
};
use std::sync::atomic::Ordering;

const ENTRY_BATCH: usize = 50;

pub(crate) struct ConnectionListingScope {
    pub view: ViewMode,
    pub architecture_mode: Mode,
}

impl GraphQueries {
    pub(crate) fn listing_catalog(
        &self,
        scope: ConnectionListingScope,
        filter: &Filter,
        cancel: &AtomicBool,
    ) -> Result<Catalog> {
        match scope.view {
            ViewMode::EntryPoints => self.entry_catalog(filter, cancel),
            ViewMode::Boundaries => {
                let (report, summary) = self
                    .architecture(scope.architecture_mode, filter, cancel)?
                    .overview()?;
                if let Some(report) = report
                    && let Some(style) = report.selected
                {
                    return Ok(Catalog {
                        cards: report
                            .groups
                            .into_iter()
                            .map(|group| Card::architecture(group, style, scope.architecture_mode))
                            .collect(),
                        empty: report.message,
                        architecture_summary: Some(summary),
                    });
                }
                let mut catalog = self.boundary_catalog(filter, cancel)?;
                catalog.architecture_summary = Some(summary);
                Ok(catalog)
            }
            ViewMode::Project => unreachable!("Project does not have a connection catalog"),
        }
    }

    fn entry_catalog(&self, filter: &Filter, cancel: &AtomicBool) -> Result<Catalog> {
        let mut cards = Vec::new();
        loop {
            ensure!(!cancel.load(Ordering::Acquire), "Catalog request cancelled");
            let page: EntryPointCatalog = self.entry_request(
                EntryPointSelection::Catalog {
                    offset: cards.len(),
                    limit: ENTRY_BATCH,
                },
                filter,
                cancel,
            )?;
            check_page(cards.len(), page.rows.len(), page.total_rows, page.more)?;
            for row in page.rows {
                let symbol = row.entry.symbol.clone();
                let view = projection::entry_points::preview(&self.graph, row)?;
                cards.push(Card::entry(symbol, view));
            }
            if !page.more {
                let empty = if page.metadata_available {
                    "No recognized entry points to display."
                } else {
                    "Refresh the graph to collect entry-point metadata."
                };
                return Ok(Catalog {
                    cards,
                    empty: empty.into(),
                    architecture_summary: None,
                });
            }
        }
    }

    fn boundary_catalog(&self, filter: &Filter, cancel: &AtomicBool) -> Result<Catalog> {
        let mut cards = Vec::new();
        loop {
            ensure!(!cancel.load(Ordering::Acquire), "Catalog request cancelled");
            let page: InvocationBoundaryCatalog = self.boundary_request(
                InvocationBoundarySelection::Catalog {
                    offset: cards.len(),
                    limit: MAX_BOUNDARY_CATALOG_PAGE,
                },
                filter,
                cancel,
            )?;
            check_page(
                cards.len(),
                page.regions.len(),
                page.total_regions,
                page.more,
            )?;
            for region in page.regions {
                cards.push(Card::boundary(region));
            }
            if !page.more {
                return Ok(Catalog {
                    cards,
                    empty: "No single-gateway regions were found in the analyzed production calls."
                        .into(),
                    architecture_summary: None,
                });
            }
        }
    }
}

fn check_page(offset: usize, count: usize, total: usize, more: bool) -> Result<()> {
    let end = offset.saturating_add(count);
    ensure!(
        end <= total && more == (end < total) && (!more || count > 0),
        "Catalog returned inconsistent pagination at offset {offset}"
    );
    Ok(())
}
