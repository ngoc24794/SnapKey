<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import type { SecretDetail } from '../types';
import { parseSecretFields, type SecretField } from '../utils/secretFields';
import { getFieldIcon, getSecretVisualMeta } from '../utils/secretMeta';
import AppIcon from './AppIcon.vue';

const props = defineProps<{
  secret: SecretDetail;
  initialIndex?: number;
  toast?: string | null;
}>();

const emit = defineEmits<{
  (e: 'copyField', payload: { field: SecretField; index: number; total: number }): void;
  (e: 'copyAll'): void;
  (e: 'edit'): void;
  (e: 'back'): void;
}>();

const fields = computed<SecretField[]>(() => parseSecretFields(props.secret.secret));
const meta = computed(() => getSecretVisualMeta(props.secret));
const selectedIndex = ref(0);
const revealedSet = ref<Set<number>>(new Set());

function syncInitialIndex(): void {
  const len = fields.value.length;
  if (len === 0) {
    selectedIndex.value = 0;
    return;
  }
  const idx = props.initialIndex ?? 0;
  selectedIndex.value = idx >= 0 && idx < len ? idx : 0;
}

watch(
  () => [props.secret.id, props.initialIndex],
  () => {
    revealedSet.value = new Set();
    syncInitialIndex();
  },
  { immediate: true },
);

function toggleReveal(idx: number): void {
  const next = new Set(revealedSet.value);
  if (next.has(idx)) {
    next.delete(idx);
  } else {
    next.add(idx);
  }
  revealedSet.value = next;
}

function isFieldVisible(field: SecretField, idx: number): boolean {
  return !field.sensitive || revealedSet.value.has(idx);
}

function triggerCopyField(idx: number): void {
  const field = fields.value[idx];
  if (!field) return;
  emit('copyField', {
    field,
    index: idx,
    total: fields.value.length,
  });
}

function handleKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault();
    emit('back');
    return;
  }
  if (e.key === 'ArrowDown') {
    e.preventDefault();
    if (fields.value.length > 0) {
      selectedIndex.value = (selectedIndex.value + 1) % fields.value.length;
    }
    return;
  }
  if (e.key === 'ArrowUp') {
    e.preventDefault();
    if (fields.value.length > 0) {
      selectedIndex.value =
        (selectedIndex.value - 1 + fields.value.length) % fields.value.length;
    }
    return;
  }
  if (e.key === 'Enter' && e.shiftKey) {
    e.preventDefault();
    emit('copyAll');
    return;
  }
  if (e.key === 'Enter') {
    e.preventDefault();
    triggerCopyField(selectedIndex.value);
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === 'e') {
    e.preventDefault();
    emit('edit');
    return;
  }
  if (!e.ctrlKey && !e.altKey && !e.metaKey && e.key.toLowerCase() === 'h') {
    e.preventDefault();
    toggleReveal(selectedIndex.value);
    return;
  }
  if (!e.ctrlKey && !e.altKey && !e.metaKey && /^[1-9]$/.test(e.key)) {
    const idx = Number(e.key) - 1;
    if (idx < fields.value.length) {
      e.preventDefault();
      selectedIndex.value = idx;
      triggerCopyField(idx);
    }
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown);
});
</script>

<template>
  <div class="relative w-full h-full flex flex-col bg-surface text-on-surface overflow-hidden">
    <header class="h-12 shrink-0 px-4 border-b border-outline-subtle flex items-center justify-between gap-3 bg-surface">
      <div class="flex items-center gap-2 min-w-0">
        <button
          type="button"
          aria-label="Quay lại danh sách"
          class="inline-flex items-center gap-1 px-2 py-1 rounded-[6px] text-on-surface-subtle hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast ease-out shrink-0"
          @click="emit('back')"
        >
          <AppIcon name="arrow_back" :size="18" />
          <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface-muted">Esc</kbd>
        </button>
        <span
          class="flex items-center justify-center w-6 h-6 rounded-[5px] shrink-0"
          :class="meta.badgeClass"
        >
          <AppIcon :name="meta.icon" :size="14" />
        </span>
        <h1 class="text-[14px] font-semibold tracking-[-0.1px] text-on-surface truncate">
          {{ secret.title }}
        </h1>
        <span class="font-mono text-[10px] px-1.5 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface-muted shrink-0">
          {{ fields.length }} trường
        </span>
      </div>

      <button
        type="button"
        class="h-7 inline-flex items-center gap-1.5 px-2.5 rounded-[6px] bg-surface-subtle border border-outline text-[11px] text-on-surface-subtle hover:text-on-surface hover:border-accent/50 transition-colors duration-fast ease-out shrink-0"
        @click="emit('copyAll')"
      >
        <span>Copy tất cả</span>
        <kbd class="font-mono text-[10px] text-on-surface-muted">Shift+↵</kbd>
      </button>
    </header>

    <div class="flex-1 overflow-y-auto palette-scroll p-2">
      <ul role="listbox" aria-label="Danh sách trường Secret" class="flex flex-col gap-1">
        <li
          v-for="(field, idx) in fields"
          :key="`${idx}-${field.key}`"
          role="option"
          :aria-selected="idx === selectedIndex"
          class="relative flex items-center justify-between gap-3 h-[50px] px-3 rounded-[6px] cursor-pointer transition-colors duration-fast ease-out"
          :class="idx === selectedIndex ? 'bg-surface-active' : 'hover:bg-surface-elevated'"
          @mouseenter="selectedIndex = idx"
          @click="triggerCopyField(idx)"
        >
          <span
            v-if="idx === selectedIndex"
            class="absolute left-0 top-2 bottom-2 w-0.5 rounded-full bg-accent"
            aria-hidden="true"
          />

          <div class="flex items-center gap-3 min-w-0 flex-1">
            <kbd
              class="w-6 h-6 rounded-[4px] flex items-center justify-center font-mono text-[11px] font-semibold shrink-0 border"
              :class="
                idx === selectedIndex
                  ? 'bg-primary text-on-primary border-primary'
                  : 'bg-surface-elevated text-on-surface-muted border-outline'
              "
            >
              {{ idx < 9 ? idx + 1 : '·' }}
            </kbd>

            <span class="w-[132px] shrink-0 inline-flex items-center gap-1.5 font-mono text-[12px] font-medium text-on-surface-subtle truncate">
              <AppIcon :name="getFieldIcon(field.key)" :size="13" class="text-on-surface-muted" />
              <span class="truncate">{{ field.key }}</span>
            </span>

            <span
              class="flex-1 min-w-0 font-mono text-[13px] truncate"
              :class="
                isFieldVisible(field, idx)
                  ? 'text-on-surface-active'
                  : 'text-on-surface-muted tracking-widest select-none'
              "
            >
              {{ isFieldVisible(field, idx) ? field.value : '••••••••••••' }}
            </span>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <button
              v-if="field.sensitive"
              type="button"
              :aria-label="isFieldVisible(field, idx) ? 'Ẩn giá trị' : 'Hiện giá trị'"
              class="w-7 h-7 rounded-[6px] flex items-center justify-center text-on-surface-muted hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast"
              @click.stop="toggleReveal(idx)"
            >
              <AppIcon :name="isFieldVisible(field, idx) ? 'visibility_off' : 'visibility'" :size="15" />
            </button>

            <button
              v-if="idx === selectedIndex"
              type="button"
              class="font-mono text-[10px] font-medium px-2 py-0.5 rounded-sm bg-surface-elevated text-on-surface border border-accent/40 hover:bg-accent/20 hover:border-accent cursor-pointer transition-colors duration-fast"
              @click.stop="triggerCopyField(idx)"
            >
              ↵ Copy
            </button>
          </div>
        </li>
      </ul>
    </div>

    <div
      v-if="toast"
      role="status"
      aria-live="polite"
      class="absolute bottom-10 right-3 inline-flex items-center gap-2 px-3 py-2 rounded-md bg-surface-elevated border border-success/40 shadow-lg transition-opacity duration-view ease-out"
    >
      <AppIcon name="check_circle" :size="16" class="text-success" />
      <span class="text-[12px] text-on-surface">{{ toast }}</span>
    </div>

    <footer class="h-8 shrink-0 px-4 border-t border-outline-subtle bg-surface-elevated/60 flex items-center justify-between text-[11px] text-on-surface-muted">
      <div class="flex items-center gap-2.5">
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">1–9</kbd>
          <span>Copy nhanh</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">↑↓</kbd>
          <span>Chọn</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">↵</kbd>
          <span>Copy</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">H</kbd>
          <span>Hiện/Ẩn</span>
        </span>
      </div>
      <div class="flex items-center gap-2.5">
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Ctrl+E</kbd>
          <span>Sửa</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Esc</kbd>
          <span>Quay lại</span>
        </span>
      </div>
    </footer>
  </div>
</template>
