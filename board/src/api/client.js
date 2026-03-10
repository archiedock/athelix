import axios from 'axios'

const client = axios.create({
  baseURL: import.meta.env.VITE_API_URL || '/api',
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json'
  }
})

export async function getColumns() {
  const { data } = await client.get('/columns')
  return data
}

export async function getTasks() {
  const { data } = await client.get('/tasks')
  return data
}

export async function createTask(task) {
  const { data } = await client.post('/tasks', task)
  return data
}

export async function updateTask(id, updates) {
  const { data } = await client.patch(`/tasks/${id}`, updates)
  return data
}

export async function deleteTask(id) {
  await client.delete(`/tasks/${id}`)
}

export default client
