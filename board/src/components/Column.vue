<script setup>
import TaskCard from './TaskCard.vue'

defineProps({
  column: {
    type: Object,
    required: true,
  },
  tasks: {
    type: Array,
    default: () => [],
  },
  isLast: {
    type: Boolean,
    default: false,
  },
})

defineEmits(['advance-task', 'delete-task'])
</script>

<template>
  <article class="column">
    <header class="column-header">
      <div>
        <h2>{{ column.name }}</h2>
        <p>{{ column.description }}</p>
      </div>
      <span class="column-count">{{ tasks.length }}</span>
    </header>

    <div class="task-list">
      <TaskCard
        v-for="task in tasks"
        :key="task.id"
        :task="task"
        :is-last="isLast"
        @advance="$emit('advance-task', task)"
        @delete="$emit('delete-task', task.id)"
      />
      <p v-if="!tasks.length" class="column-empty">当前列还没有任务。</p>
    </div>
  </article>
</template>
