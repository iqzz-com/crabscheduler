use axum::extract::{Extension, Query, State};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use cs_core::api::{DashboardOverview, DashboardSummary, WorkspaceDashboard};
use cs_core::model::AgentStatus;
use serde::Deserialize;
use utoipa::IntoParams;

use super::console::Access;
use crate::error::ApiError;
use crate::state::AppState;
use crate::workspaces::WorkspaceRegistry;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct DashboardQuery {
    range_hours: Option<i64>,
}

fn range_cutoff(range_hours: Option<i64>) -> Result<Option<DateTime<Utc>>, ApiError> {
    let range_hours = range_hours.unwrap_or(24);
    if range_hours < 0 {
        return Err(ApiError::bad_request("rangeHours must be zero or greater"));
    }
    if range_hours == 0 {
        return Ok(None);
    }
    Ok(Some(
        Utc::now()
            .checked_sub_signed(Duration::hours(range_hours))
            .ok_or_else(|| ApiError::bad_request("rangeHours is too large"))?,
    ))
}

async fn workspace_summary(
    state: &AppState,
    queued_after: Option<DateTime<Utc>>,
) -> Result<DashboardSummary, ApiError> {
    let mut summary = state.store.dashboard_summary(queued_after).await?;
    let agents = state.store.list_agents().await?;
    summary.agents_total = agents.len() as i64;
    summary.agents_online = agents
        .iter()
        .filter(|entry| entry.agent.status == AgentStatus::Online)
        .count() as i64;
    Ok(summary)
}

#[utoipa::path(
    get,
    path = "/api/v1/dashboard/summary",
    tag = "Console",
    params(DashboardQuery),
    security(("ConsoleSession" = [])),
    responses((status = 200, description = "Dashboard counters", body = DashboardSummary))
)]
pub async fn summary(
    State(state): State<AppState>,
    Query(query): Query<DashboardQuery>,
) -> Result<Json<DashboardSummary>, ApiError> {
    let queued_after = range_cutoff(query.range_hours)?;
    Ok(Json(workspace_summary(&state, queued_after).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/dashboard/overview",
    tag = "Console",
    params(DashboardQuery),
    security(("ConsoleSession" = [])),
    responses((status = 200, description = "Dashboard counters across all accessible workspaces", body = DashboardOverview))
)]
pub(super) async fn overview(
    Extension(registry): Extension<WorkspaceRegistry>,
    Extension(access): Extension<Access>,
    Query(query): Query<DashboardQuery>,
) -> Result<Json<DashboardOverview>, ApiError> {
    let queued_after = range_cutoff(query.range_hours)?;
    let states = registry.snapshot().await;
    let default = registry.default_name().await;
    let mut names: Vec<String> = states
        .keys()
        .filter(|name| access.allows(name))
        .cloned()
        .collect();
    names.sort_by(|left, right| {
        let left_default = default.as_deref() == Some(left.as_str());
        let right_default = default.as_deref() == Some(right.as_str());
        right_default
            .cmp(&left_default)
            .then_with(|| left.cmp(right))
    });
    let mut workspaces = Vec::with_capacity(names.len());
    for name in names {
        let summary = workspace_summary(&states[&name], queued_after).await?;
        workspaces.push(WorkspaceDashboard {
            workspace: name,
            summary,
        });
    }
    let summary = aggregate(&workspaces);
    Ok(Json(DashboardOverview {
        summary,
        workspaces,
    }))
}

fn aggregate(workspaces: &[WorkspaceDashboard]) -> DashboardSummary {
    let mut total = DashboardSummary {
        jobs_total: 0,
        jobs_enabled: 0,
        agents_total: 0,
        agents_online: 0,
        runs_count: 0,
        runs_succeeded: 0,
        runs_failed: 0,
        runs_timeout: 0,
        runs_queued: 0,
        runs_running: 0,
        runs_canceled: 0,
        success_rate: 0.0,
        slow_tasks: Vec::new(),
    };
    for item in workspaces {
        let summary = &item.summary;
        total.jobs_total += summary.jobs_total;
        total.jobs_enabled += summary.jobs_enabled;
        total.agents_total += summary.agents_total;
        total.agents_online += summary.agents_online;
        total.runs_count += summary.runs_count;
        total.runs_succeeded += summary.runs_succeeded;
        total.runs_failed += summary.runs_failed;
        total.runs_timeout += summary.runs_timeout;
        total.runs_queued += summary.runs_queued;
        total.runs_running += summary.runs_running;
        total.runs_canceled += summary.runs_canceled;
        total.slow_tasks.extend(summary.slow_tasks.iter().cloned());
    }
    let finished = total.runs_succeeded + total.runs_failed + total.runs_timeout;
    if finished > 0 {
        total.success_rate = total.runs_succeeded as f64 / finished as f64 * 100.0;
    }
    total.slow_tasks.sort_by(|left, right| {
        right
            .average_duration_ms
            .total_cmp(&left.average_duration_ms)
            .then_with(|| right.max_duration_ms.cmp(&left.max_duration_ms))
            .then_with(|| right.runs.cmp(&left.runs))
            .then_with(|| left.job_name.cmp(&right.job_name))
    });
    total.slow_tasks.truncate(5);
    total
}
