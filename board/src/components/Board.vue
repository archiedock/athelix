<script setup>
import { onMounted, reactive } from 'vue'
import { useBoardStore } from '../stores/board'
import Column from './Column.vue'

const store = useBoardStore()

const draft = reactive({
  title: '',
  description: '',
  priority: 'medium',
  status: 'backlog',
})

onMounted(() => {
  store.fetchBoard()
})

async function handleCreateTask() {
  if (!draft.title.trim() || !store.board) {
    return
  }

  await store.createTask({
    title: draft.title.trim(),
    description: draft.description.trim(),
    priority: draft.priority,
    status: draft.status,
    board_id: store.board.id,
  })

  draft.title = ''
  draft.description = ''
  draft.priority = 'medium'
  draft.status = 'backlog'
}

function handleAdvance(task, currentIndex) {
  const nextColumn = store.columns[currentIndex + 1]
  if (nextColumn) {
    store.moveTask(task.id, nextColumn.id)
  }
}
</script>

<template>
  <main class="app-shell">
    <section class="hero">
      <div>
        <p class="eyebrow">Athelix</p>
        <h1>{{ store.board?.name || 'Athelix Workflow Board' }}</h1>
        <p class="hero-copy">
          {{ store.board?.description || 'Plan-driven workflow for solo AI-assisted delivery.' }}
        </p>
      </div>
      <button class="ghost-button" @click="store.fetchBoard">刷新看板</button>
    </section>

    <section class="summary-grid">
      <article class="summary-card">
        <span>总任务</span>
        <strong>{{ store.summary.totalTasks }}</strong>
      </article>
      <article class="summary-card">
        <span>进行中</span>
        <strong>{{ store.summary.activeTasks }}</strong>
      </article>
      <article class="summary-card">
        <span>已完成</span>
        <strong>{{ store.summary.doneTasks }}</strong>
      </article>
    </section>

    <section class="composer">
      <div class="composer-field composer-title">
        <label for="task-title">新增任务</label>
        <input id="task-title" v-model="draft.title" placeholder="例如：拆分 task-manager skill" />
      </div>
      <div class="composer-field">
        <label for="task-priority">优先级</label>
        <select id="task-priority" v-model="draft.priority">
          <option value="low">Low</option>
          <option value="medium">Medium</option>
          <option value="high">High</option>
        </select>
      </div>
      <div class="composer-field">
        <label for="task-status">阶段</label>
        <select id="task-status" v-model="draft.status">
          <option v-for="column in store.columns" :key="column.id" :value="column.id">
            {{ column.name }}
          </option>
        </select>
      </div>
      <div class="composer-field composer-title">
        <label for="task-description">描述</label>
        <input id="task-description" v-model="draft.description" placeholder="补充背景、限制和验收标准" />
      </div>
      <button class="primary-button" :disabled="store.saving" @click="handleCreateTask">
        {{ store.saving ? '保存中...' : '创建任务' }}
      </button>
    </section>

    <section v-if="store.error" class="error-banner">
      {{ store.error }}
    </section>

    <section v-if="store.loading" class="board-loading">
      正在加载看板数据...
    </section>

    <section v-else class="board-grid">
      <Column
        v-for="(column, index) in store.columns"
        :key="column.id"
        :column="column"
        :tasks="store.tasksByColumn[column.id] || []"
        :is-last="index === store.columns.length - 1"
        @advance-task="(task) => handleAdvance(task, index)"
        @delete-task="store.removeTask"
      />
    </section>
  </main>
</template>
