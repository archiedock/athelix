import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import * as api from '../api/client'

export const useBoardStore = defineStore('board', () => {
  const columns = ref([])
  const tasks = ref([])
  const loading = ref(false)
  const error = ref(null)

  const tasksByColumn = computed(() => {
    const grouped = {}
    for (const col of columns.value) {
      grouped[col.id] = tasks.value.filter(t => t.columnId === col.id)
    }
    return grouped
  })

  async function fetchBoard() {
    loading.value = true
    error.value = null
    try {
      const [cols, tsk] = await Promise.all([
        api.getColumns(),
        api.getTasks()
      ])
      columns.value = cols
      tasks.value = tsk
    } catch (e) {
      error.value = e.message
    } finally {
      loading.value = false
    }
  }

  async function createTask(task) {
    const newTask = await api.createTask(task)
    tasks.value.push(newTask)
    return newTask
  }

  async function updateTask(id, updates) {
    const updated = await api.updateTask(id, updates)
    const idx = tasks.value.findIndex(t => t.id === id)
    if (idx !== -1) tasks.value[idx] = updated
    return updated
  }

  async function deleteTask(id) {
    await api.deleteTask(id)
    tasks.value = tasks.value.filter(t => t.id !== id)
  }

  async function moveTask(taskId, newColumnId) {
    return updateTask(taskId, { columnId: newColumnId })
  }

  return {
    columns,
    tasks,
    loading,
    error,
    tasksByColumn,
    fetchBoard,
    createTask,
    updateTask,
    deleteTask,
    moveTask
  }
})
