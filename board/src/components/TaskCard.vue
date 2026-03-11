<script setup>
defineProps({
  task: {
    type: Object,
    required: true,
  },
  isLast: {
    type: Boolean,
    default: false,
  },
})

defineEmits(['advance', 'delete'])
</script>

<template>
  <article class="task-card">
    <div class="task-card-top">
      <span class="priority-pill" :data-priority="task.priority">{{ task.priority }}</span>
      <button class="icon-button" @click="$emit('delete')" title="删除任务">×</button>
    </div>

    <h3>{{ task.title }}</h3>
    <p>{{ task.description || '没有补充描述。' }}</p>

    <div v-if="task.tags?.length" class="tag-row">
      <span v-for="tag in task.tags" :key="tag" class="tag-chip">{{ tag }}</span>
    </div>

    <footer class="task-card-footer">
      <span>{{ task.assignee || 'unassigned' }}</span>
      <button v-if="!isLast" class="ghost-inline" @click="$emit('advance')">推进到下一列</button>
    </footer>
  </article>
</template>
