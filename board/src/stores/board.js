import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import * as api from '../api/client'

export const useBoardStore = defineStore('board', () => {
  const board = ref(null)
  const columns = ref([])
  const tasks = ref([])
  const loading = ref(false)
  const saving = ref(false)
  const error = ref(null)

  const tasksByColumn = computed(() =>
    columns.value.reduce((grouped, column) => {
      grouped[column.id] = tasks.value.filter((task) => task.status === column.id)
      return grouped
    }, {})
  )

  const summary = computed(() => ({
    totalTasks: tasks.value.length,
    activeTasks: tasks.value.filter((task) => task.status !== 'done').length,
    doneTasks: tasks.value.filter((task) => task.status === 'done').length,
  }))

  async function fetchBoard() {
    loading.value = true
    error.value = null
    try {
      const data = await api.getBoard()
      board.value = data.board
      columns.value = data.columns
      tasks.value = data.tasks
    } catch (err) {
      error.value = err.response?.data?.error || err.message || '加载看板失败'
    } finally {
      loading.value = false
    }
  }

  async function createTask(payload) {
    saving.value = true
    error.value = null
    try {
      const created = await api.createTask(payload)
      tasks.value.push(created)
      return created
    } catch (err) {
      error.value = err.response?.data?.error || err.message || '创建任务失败'
      throw err
    } finally {
      saving.value = false
    }
  }

  async function updateTask(id, updates) {
    saving.value = true
    error.value = null
    try {
      const updated = await api.updateTask(id, updates)
      const index = tasks.value.findIndex((task) => task.id === id)
      if (index !== -1) {
        tasks.value[index] = updated
      }
      return updated
    } catch (err) {
      error.value = err.response?.data?.error || err.message || '更新任务失败'
      throw err
    } finally {
      saving.value = false
    }
  }

  async function moveTask(taskId, nextStatus) {
    return updateTask(taskId, { status: nextStatus })
  }

  async function removeTask(taskId) {
    saving.value = true
    error.value = null
    try {
      await api.deleteTask(taskId)
      tasks.value = tasks.value.filter((task) => task.id !== taskId)
    } catch (err) {
      error.value = err.response?.data?.error || err.message || '删除任务失败'
      throw err
    } finally {
      saving.value = false
    }
  }

  return {
    board,
    columns,
    tasks,
    loading,
    saving,
    error,
    tasksByColumn,
    summary,
    fetchBoard,
    createTask,
    updateTask,
    moveTask,
    removeTask,
  }
})
