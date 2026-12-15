<template>
  <div>
    <div class="panel-toolbar">
      <div class="panel-intro text-body-2 text-medium-emphasis">{{ $t('列出所有工作空间绑定的执行节点，与顶部工作空间选择无关。') }}</div>
      <div class="panel-actions">
        <v-btn variant="outlined" prepend-icon="mdi-refresh" :loading="loading" @click="load(false)">{{ $t('刷新') }}</v-btn>
      </div>
    </div>

    <v-alert v-if="error" type="error" variant="tonal" class="mb-4" role="alert">
      {{ error }} <v-btn variant="text" @click="load(false)">{{ $t('重试') }}</v-btn>
    </v-alert>

    <v-skeleton-loader v-if="agents.length === 0 && loading" type="table-row" class="surface-card" />

    <ResponsiveTable v-else-if="agents.length > 0" class="surface-card" :label="$t('客户端节点列表')" density="compact">
      <thead>
        <tr>
          <th scope="col">{{ $t('节点') }}</th>
          <th scope="col">{{ $t('工作空间') }}</th>
          <th scope="col">{{ $t('状态') }}</th>
          <th scope="col">{{ $t('已安装版本') }}</th>
          <th scope="col">{{ $t('最近心跳') }}</th>
          <th scope="col">{{ $t('并发容量') }}</th>
          <th scope="col">{{ $t('执行中') }}</th>
          <th scope="col">{{ $t('Agent 版本') }}</th>
          <th scope="col">{{ $t('标签') }}</th>
          <th scope="col">{{ $t('日志') }}</th>
        </tr>
      </thead>
      <tbody role="rowgroup">
        <tr v-for="agent in agents" :key="agent.id" role="row">
          <td role="cell">
            <span class="font-weight-medium text-truncate">{{ agent.name }}</span>
            <div class="text-caption text-medium-emphasis mono">{{ agent.hostname }}</div>
          </td>
          <td role="cell" :data-label="$t('工作空间')">{{ agent.workspace || '—' }}</td>
          <td role="cell" :data-label="$t('状态')">
            <div class="d-flex align-center flex-wrap ga-1">
              <v-chip :color="agent.status === 'online' ? 'success' : 'error'"
                :prepend-icon="agent.status === 'online' ? 'mdi-check-circle-outline' : 'mdi-close-circle-outline'"
                size="x-small" variant="tonal" label>
                {{ agent.status === 'online' ? $t('在线') : $t('离线') }}
              </v-chip>
              <v-chip :color="agent.acceptsTasks ? 'info' : 'warning'"
                :prepend-icon="agent.acceptsTasks ? 'mdi-play-circle-outline' : 'mdi-pause-circle-outline'"
                size="x-small" variant="tonal" label>
                {{ agent.acceptsTasks ? $t('接收任务') : $t('停止接收') }}
              </v-chip>
            </div>
          </td>
          <td role="cell" :data-label="$t('已安装版本')">
            <code v-if="agent.localScriptRelease" :title="agent.localScriptRelease.versionId">{{ agent.localScriptRelease.versionId.slice(0, 12) }}</code>
            <span v-else class="text-medium-emphasis">—</span>
          </td>
          <td role="cell" :data-label="$t('最近心跳')">{{ formatRelative(agent.lastHeartbeatAt) }}</td>
          <td role="cell" :data-label="$t('并发容量')">{{ agent.capacityOverride ?? agent.capacity }}</td>
          <td role="cell" :data-label="$t('执行中')">{{ agent.runningCount }}</td>
          <td role="cell" :data-label="$t('Agent 版本')"><span class="mono">v{{ agent.version }}</span></td>
          <td role="cell" :data-label="$t('标签')">
            <div v-if="labelsOf(agent).length" class="d-flex flex-wrap ga-1">
              <v-chip v-for="label in labelsOf(agent)" :key="label" size="x-small" variant="tonal" label>{{ label }}</v-chip>
            </div>
            <span v-else class="text-medium-emphasis">—</span>
          </td>
          <td role="cell" :data-label="$t('日志')">
            <v-btn icon="mdi-console-line" variant="text" size="x-small"
              :aria-label="$t('查看节点日志') + ' ' + agent.name" :title="$t('查看节点日志')"
              @click="openLogs(agent)" />
          </td>
        </tr>
      </tbody>
    </ResponsiveTable>

    <p v-else class="text-body-2 text-medium-emphasis mt-4 mb-0">{{ $t('还没有注册的执行节点') }}</p>

    <AgentLogsDialog v-model="logsOpen" :agent="logTarget" />
  </div>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'

import { agentsApi } from '@/api'
import AgentLogsDialog from '@/components/AgentLogsDialog.vue'
import ResponsiveTable from '@/components/ResponsiveTable.vue'
import type { Agent, AgentOverview } from '@/types'
import { formatRelative } from '@/utils/format'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const agents = ref<AgentOverview[]>([])
const loading = ref(true)
const error = ref('')
const logsOpen = ref(false)
const logTarget = ref<AgentOverview | null>(null)

let timer: number | undefined

async function load(silent: boolean) {
  if (!silent) loading.value = true
  try {
    agents.value = await agentsApi.listAll()
    error.value = ''
  } catch (err) {
    error.value = err instanceof Error ? err.message : t('读取执行节点失败')
  } finally {
    loading.value = false
  }
}

function labelsOf(agent: Agent): string[] {
  const labels = Object.entries(agent.labels).map(([key, value]) => `${key}=${value}`)
  if (agent.label.trim()) labels.unshift(agent.label)
  return labels
}

function openLogs(agent: AgentOverview) {
  logTarget.value = agent
  logsOpen.value = true
}

// Keep the open log dialog bound to the freshest snapshot of its node.
watch(agents, (list) => {
  const current = logTarget.value
  if (!current) return
  logTarget.value = list.find(agent => agent.id === current.id) ?? current
})

onMounted(() => {
  void load(false)
  timer = window.setInterval(() => {
    if (!document.hidden) void load(true)
  }, 30_000)
})

onUnmounted(() => window.clearInterval(timer))
</script>

<style scoped>
.panel-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  margin-bottom: 12px;
}

.panel-intro {
  flex: 1 1 22rem;
  min-width: 0;
}

/* Stay on the right even when the intro wraps onto its own line. */
.panel-actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
  margin-left: auto;
}
</style>
