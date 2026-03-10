<template>
  <div 
    class="bg-white rounded-lg shadow-sm border border-gray-200 p-3 cursor-pointer hover:shadow-md transition-shadow"
    @click="$emit('click', task)"
  >
    <h4 class="font-medium text-gray-900 text-sm mb-1">{{ task.title }}</h4>
    <p v-if="task.description" class="text-gray-500 text-xs mb-2 line-clamp-2">
      {{ task.description }}
    </p>
    <div class="flex items-center justify-between">
      <div class="flex gap-1">
        <span 
          v-for="tag in task.tags" 
          :key="tag"
          class="px-2 py-0.5 bg-gray-100 text-gray-600 text-xs rounded"
        >
          {{ tag }}
        </span>
      </div>
      <div v-if="task.assignee" class="w-6 h-6 rounded-full bg-blue-500 text-white text-xs flex items-center justify-center">
        {{ task.assignee.charAt(0).toUpperCase() }}
      </div>
    </div>
  </div>
</template>

<script setup>
defineProps({
  task: {
    type: Object,
    required: true
  }
})

defineEmits(['click'])
</script>
