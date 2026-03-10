<template>
  <div class="bg-gray-50 rounded-lg p-3 min-w-[280px] max-w-[320px] flex flex-col">
    <div class="flex items-center justify-between mb-3 px-1">
      <h3 class="font-semibold text-gray-700">{{ column.name }}</h3>
      <span class="text-xs text-gray-500 bg-gray-200 px-2 py-0.5 rounded-full">
        {{ tasks.length }}
      </span>
    </div>
    
    <div class="flex-1 overflow-y-auto space-y-2 min-h-[200px]">
      <TaskCard
        v-for="task in tasks"
        :key="task.id"
        :task="task"
        @click="$emit('task-click', task)"
      />
    </div>

    <button 
      @click="$emit('add-task', column.id)"
      class="mt-3 w-full py-2 text-sm text-gray-500 hover:text-gray-700 hover:bg-gray-100 rounded transition-colors flex items-center justify-center gap-1"
    >
      <span class="text-lg">+</span> 添加任务
    </button>
  </div>
</template>

<script setup>
import TaskCard from './TaskCard.vue'

defineProps({
  column: {
    type: Object,
    required: true
  },
  tasks: {
    type: Array,
    default: () => []
  }
})

defineEmits(['add-task', 'task-click'])
</script>
