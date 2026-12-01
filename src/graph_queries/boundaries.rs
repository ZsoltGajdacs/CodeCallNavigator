//! Read invocation boundary membership from the graph query backend.
use super::*;
use codecallnavigator::{
    query::{
        InvocationBoundaryNeighborhood, InvocationBoundaryRegion, InvocationBoundarySelection,
    },
    search::ClassIdentity,
};
use projection::boundaries;

impl GraphQueries {
    pub(crate) fn boundary_focus(
        &self,
        gateway: &ClassIdentity,
        request: &projection::Request,
        cancel: &AtomicBool,
    ) -> Result<projection::GraphView> {
        let limit = boundaries::MEMBERS_PER_PAGE;
        let load = |page: usize| -> Result<InvocationBoundaryNeighborhood> {
            self.boundary_request(
                InvocationBoundarySelection::Neighborhood {
                    gateway: gateway.clone(),
                    depth: request.depth,
                    offset: page.saturating_mul(limit),
                    limit,
                },
                &request.filter,
                cancel,
            )
        };
        let mut detail = load(request.page)?;
        let pages = detail
            .eligible_members
            .saturating_sub(1)
            .div_ceil(limit)
            .max(1);
        if request.page >= pages {
            detail = load(pages - 1)?;
        }
        let Some(region) = detail.region else {
            return Ok(projection::GraphView::default());
        };
        let summary = format!(
            "{} of {} members within depth {}",
            detail.eligible_members, region.total_members, request.depth
        );
        let mut view = boundaries::project(&self.graph, region, pages, false)?;
        view.message = summary;
        Ok(view)
    }

    pub(crate) fn boundary_preview(
        &self,
        mut region: InvocationBoundaryRegion,
        filter: &Filter,
        cancel: &AtomicBool,
    ) -> Result<projection::GraphView> {
        const PREVIEW_NEIGHBORS: usize = 4;
        if region.total_members > PREVIEW_NEIGHBORS + 1 {
            let detail: InvocationBoundaryNeighborhood = self.boundary_request(
                InvocationBoundarySelection::Neighborhood {
                    gateway: region.gateway,
                    depth: 1,
                    offset: 0,
                    limit: PREVIEW_NEIGHBORS,
                },
                filter,
                cancel,
            )?;
            region = detail
                .region
                .context("The boundary is unavailable in this generation")?;
        }
        boundaries::project(&self.graph, region, 1, true)
    }

    pub(super) fn boundary_request<T: serde::de::DeserializeOwned>(
        &self,
        selection: InvocationBoundarySelection,
        filter: &Filter,
        cancel: &AtomicBool,
    ) -> Result<T> {
        self.semantic_result(
            Query::InvocationBoundaries {
                selection,
                filter: Some(filter.clone()),
            },
            cancel,
        )
    }
}
