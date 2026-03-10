<template>
  <div class="h-screen flex flex-col bg-gray-100">
    <!-- Header -->
    <header class="bg-white border-b border-gray-200 px-6 py-4">
      <div class="flex items-center justify-between">
        <h1 class="text-xl font-bold text-gray-900">看板</h1>
        <button 
          @click="refreshBoard"
          class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors text-sm"
        >
          刷新
        </button>
      </div>
    </header>

    <!-- Board Content -->
    <main class="flex-1 overflow-x-auto overflow-y-hidden p-6">
      <div v-if="store.loading" class="flex items-center justify-center h-full">
        <div class="text-gray-500">加载中...</div>
      </div>

      <div v-else-if="store.error" class="flex items-center justify-center h-full">
        <div class="text-red-500">错误: {{ store.error }}</div>
      </div>

      <div v-else class="flex gap-4 h-full">
        <Column
          v-for="column in store.columns"
          :key="column.id"
          :column="column"
          :tasks="store.tasksByColumn[column.id] || []"
          @add-task="handleAddTask"
          @task-click="handleTaskClick"
        />
      </div>
    </main>
  </div>
</template>

<script setup>
import { onMounted } from 'vue'
import { useBoardStore } from '../stores/board'
import Column from './Column.vue'

const store = useBoardStore()

onMounted(() => {
  store.fetchBoard()
})

function refreshBoard() {
  store.fetchBoard()
}

function handleAddTask(columnId) {
  // TODO: 打开添加任务弹窗
  console.log('Add task to column:', columnId)
}

function handleTaskClick(task) {
  // TODO: 打开任务详情弹窗
  console.log('Task clicked:', task)
}
</script>
