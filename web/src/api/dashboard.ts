import type { DashboardOverview, DashboardSummary } from '@/types'

import { api, globalApi } from './client'

export const dashboardApi = {
  summary: (rangeHours = 24) => api.get<DashboardSummary>(`/dashboard/summary?rangeHours=${rangeHours}`),
  overview: (rangeHours = 24) =>
    globalApi.get<DashboardOverview>(`/dashboard/overview?rangeHours=${rangeHours}`),
}
