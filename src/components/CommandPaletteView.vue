<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { highlightTitle, useFuzzySearch } from '../composables/useFuzzySearch';
import type { SecretSummary } from '../types';
import { getSecretVisualMeta } from '../utils/secretMeta';
import AppIcon from './AppIcon.vue';
import QuickInspectorPane from './QuickInspectorPane.vue';

const props = defineProps<{
  secrets: SecretSummary[];
  isDev: boolean;
  seeding?: boolean;
  toast?: string | null;
}>();

const emit = defineEmits<{
  (e: 'copy', id: string): void;
  (e: 'openFields', id: string): void;
  (e: 'copyFullFromInspector', id: string): void;
  (e: 'copyLine', value: string): void;
  (e: 'create'): void;
  (e: 'edit', id: string): void;
  (e: 'deleteMany', ids: string[]): void;
  (e: 'lock'): void;
  (e: 'seed'): void;
  (e: 'settings'): void;
  (e: 'hide'): void;
}>();

const query = ref('');
const selectedIndex = ref(0);
const inspectorOpen = ref(false);
const selectMode = ref(false);
const selectedIds = ref<string[]>([]);
const confirmBulkDelete = ref(false);
const searchRef = ref<HTMLInputElement | null>(null);
const rowRefs = ref<HTMLElement[]>([]);

let bulkResetTimer: ReturnType<typeof setTimeout> | null = null;

const secretsRef = computed(() => props.secrets);
const { results: filteredItems } = useFuzzySearch(secretsRef, query);

const activeItem = computed<SecretSummary | null>(
  () => filteredItems.value[selectedIndex.value] ?? null,
);

const selectedSet = computed(() => new Set(selectedIds.value));
const selectedCount = computed(() => selectedIds.value.length);
const allFilteredSelected = computed(
  () =>
    filteredItems.value.length > 0 &&
    filteredItems.value.every((item) => selectedSet.value.has(item.id)),
);

watch(filteredItems, (list) => {
  if (selectedIndex.value >= list.length) {
    selectedIndex.value = Math.max(0, list.length - 1);
  }
});

watch(
  () => props.secrets,
  (list) => {
    const valid = new Set(list.map((s) => s.id));
    selectedIds.value = selectedIds.value.filter((id) => valid.has(id));
    if (list.length === 0 && selectMode.value) {
      exitSelectMode();
    }
  },
);

function clearBulkTimer(): void {
  if (bulkResetTimer) {
    clearTimeout(bulkResetTimer);
    bulkResetTimer = null;
  }
}

function toggleSelectMode(): void {
  if (selectMode.value) {
    exitSelectMode();
    return;
  }
  if (props.secrets.length === 0) return;
  inspectorOpen.value = false;
  selectMode.value = true;
  selectedIds.value = [];
  confirmBulkDelete.value = false;
  clearBulkTimer();
}

function exitSelectMode(): void {
  selectMode.value = false;
  selectedIds.value = [];
  confirmBulkDelete.value = false;
  clearBulkTimer();
  focusInput();
}

function toggleItemSelected(id: string): void {
  confirmBulkDelete.value = false;
  clearBulkTimer();
  if (selectedSet.value.has(id)) {
    selectedIds.value = selectedIds.value.filter((item) => item !== id);
  } else {
    selectedIds.value = [...selectedIds.value, id];
  }
}

function toggleSelectAllFiltered(): void {
  confirmBulkDelete.value = false;
  clearBulkTimer();
  if (allFilteredSelected.value) {
    const filteredSet = new Set(filteredItems.value.map((i) => i.id));
    selectedIds.value = selectedIds.value.filter((id) => !filteredSet.has(id));
  } else {
    const merged = new Set(selectedIds.value);
    for (const item of filteredItems.value) {
      merged.add(item.id);
    }
    selectedIds.value = Array.from(merged);
  }
}

function handleBulkDeleteClick(): void {
  if (selectedIds.value.length === 0) return;
  if (!confirmBulkDelete.value) {
    confirmBulkDelete.value = true;
    clearBulkTimer();
    bulkResetTimer = setTimeout(() => {
      confirmBulkDelete.value = false;
    }, 3000);
    return;
  }
  clearBulkTimer();
  const idsToDelete = [...selectedIds.value];
  exitSelectMode();
  emit('deleteMany', idsToDelete);
}

function handlePrimaryAction(item: SecretSummary, forceCopyAll = false): void {
  if (!forceCopyAll && item.fieldCount >= 2) {
    emit('openFields', item.id);
    return;
  }
  emit('copy', item.id);
}

function handleRowClick(item: SecretSummary, idx: number): void {
  selectedIndex.value = idx;
  if (selectMode.value) {
    toggleItemSelected(item.id);
  }
}

function scrollActiveIntoView(): void {
  nextTick(() => {
    const el = rowRefs.value[selectedIndex.value];
    el?.scrollIntoView({ block: 'nearest' });
  });
}

function focusInput(): void {
  searchRef.value?.focus();
}

function handleKeydown(e: KeyboardEvent): void {
  if (e.key === 'ArrowDown') {
    e.preventDefault();
    if (filteredItems.value.length > 0) {
      selectedIndex.value = (selectedIndex.value + 1) % filteredItems.value.length;
      scrollActiveIntoView();
    }
  } else if (e.key === 'ArrowUp') {
    e.preventDefault();
    if (filteredItems.value.length > 0) {
      selectedIndex.value =
        (selectedIndex.value - 1 + filteredItems.value.length) % filteredItems.value.length;
      scrollActiveIntoView();
    }
  } else if (e.key === 'Tab') {
    e.preventDefault();
    if (!selectMode.value && activeItem.value) {
      inspectorOpen.value = !inspectorOpen.value;
    }
  } else if (e.ctrlKey && e.key.toLowerCase() === 'd') {
    e.preventDefault();
    toggleSelectMode();
  } else if (selectMode.value && e.ctrlKey && e.key.toLowerCase() === 'a') {
    const target = e.target as HTMLElement | null;
    if (!target || target.tagName !== 'INPUT' || query.value.length === 0) {
      e.preventDefault();
      toggleSelectAllFiltered();
    }
  } else if (e.key === 'Enter') {
    const target = e.target as HTMLElement | null;
    if (target && target.tagName === 'BUTTON') {
      return;
    }
    if (selectMode.value) {
      if (activeItem.value) {
        e.preventDefault();
        toggleItemSelected(activeItem.value.id);
      }
      return;
    }
    if (activeItem.value) {
      e.preventDefault();
      handlePrimaryAction(activeItem.value, e.shiftKey);
    }
  } else if (e.ctrlKey && e.key.toLowerCase() === 'n') {
    e.preventDefault();
    emit('create');
  } else if (e.ctrlKey && e.key.toLowerCase() === 'e') {
    e.preventDefault();
    if (!selectMode.value && activeItem.value) {
      emit('edit', activeItem.value.id);
    }
  } else if (e.ctrlKey && e.key.toLowerCase() === 'l') {
    e.preventDefault();
    emit('lock');
  } else if (e.ctrlKey && e.key === ',') {
    e.preventDefault();
    emit('settings');
  } else if (e.key === 'Escape') {
    e.preventDefault();
    if (selectMode.value) {
      exitSelectMode();
    } else {
      emit('hide');
    }
  }
}

onMounted(() => {
  focusInput();
  window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
  clearBulkTimer();
  window.removeEventListener('keydown', handleKeydown);
});

defineExpose({ focusInput });
</script>

<template>
  <div class="relative w-full h-full flex flex-col bg-surface text-on-surface overflow-hidden">
    <header class="h-[52px] shrink-0 px-4 border-b border-outline-subtle flex items-center gap-3 bg-surface">
      <AppIcon name="search" :size="20" class="text-on-surface-muted" />
      <input
        ref="searchRef"
        v-model="query"
        type="search"
        placeholder="Tìm secret theo tên hoặc tag..."
        class="flex-1 bg-transparent border-none p-0 text-[15px] leading-[22px] text-on-surface placeholder:text-on-surface-muted focus:ring-0 focus:outline-none"
      />
      <button
        v-if="isDev"
        type="button"
        :disabled="seeding"
        class="px-2 py-1 rounded-[6px] bg-surface-subtle border border-outline font-mono text-[11px] text-on-surface-subtle hover:text-on-surface hover:border-accent/50 transition-colors duration-fast ease-out shrink-0 disabled:opacity-50"
        @click="emit('seed')"
      >
        {{ seeding ? '...' : 'Seed' }}
      </button>
      <button
        type="button"
        class="inline-flex items-center gap-1 px-2 py-1 rounded-[6px] bg-surface-subtle border border-outline text-on-surface-subtle hover:text-on-surface hover:border-accent/50 transition-colors duration-fast ease-out shrink-0"
        @click="emit('create')"
      >
        <AppIcon name="add" :size="16" />
        <kbd class="font-mono text-[10px] font-medium text-on-surface-muted">Ctrl+N</kbd>
      </button>
      <button
        v-if="secrets.length > 0"
        type="button"
        aria-label="Chọn nhiều để xóa (Ctrl+D)"
        title="Chọn nhiều để xóa (Ctrl+D)"
        class="w-7 h-7 rounded-[6px] flex items-center justify-center transition-colors duration-fast ease-out shrink-0"
        :class="
          selectMode
            ? 'bg-error/15 text-error border border-error/40'
            : 'text-on-surface-muted hover:text-on-surface hover:bg-surface-subtle'
        "
        @click="toggleSelectMode"
      >
        <AppIcon name="checklist" :size="16" />
      </button>
      <button
        type="button"
        aria-label="Cài đặt (Ctrl+,)"
        title="Cài đặt (Ctrl+,)"
        class="w-7 h-7 rounded-[6px] flex items-center justify-center text-on-surface-muted hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast ease-out shrink-0"
        @click="emit('settings')"
      >
        <AppIcon name="settings" :size="16" />
      </button>
    </header>

    <div class="flex-1 min-h-0 flex">
      <div
        class="overflow-y-auto palette-scroll p-1"
        :class="inspectorOpen && activeItem ? 'w-[380px] shrink-0' : 'flex-1'"
      >
        <ul
          v-if="filteredItems.length > 0"
          role="listbox"
          aria-label="Kết quả tìm kiếm secret"
          class="flex flex-col gap-0.5"
        >
          <li
            v-for="(item, idx) in filteredItems"
            :key="item.id"
            :ref="(el) => { if (el) rowRefs[idx] = el as HTMLElement; }"
            role="option"
            :aria-selected="idx === selectedIndex"
            class="relative flex items-center justify-between h-[52px] px-3 rounded-[6px] cursor-pointer transition-colors duration-fast ease-out"
            :class="idx === selectedIndex ? 'bg-surface-active' : 'hover:bg-surface-elevated'"
            @click="handleRowClick(item, idx)"
            @dblclick="!selectMode && handlePrimaryAction(item)"
          >
            <span
              v-if="idx === selectedIndex"
              class="absolute left-0 top-2 bottom-2 w-0.5 rounded-full bg-accent"
              aria-hidden="true"
            />
            <div class="flex items-center gap-3 min-w-0">
              <span
                v-if="selectMode"
                class="w-[18px] h-[18px] rounded-[4px] border flex items-center justify-center shrink-0 transition-colors duration-fast"
                :class="
                  selectedSet.has(item.id)
                    ? 'bg-primary border-primary text-on-primary'
                    : 'bg-surface border-outline text-transparent'
                "
              >
                <AppIcon name="check" :size="12" />
              </span>
              <span
                class="flex items-center justify-center w-8 h-8 rounded-[6px] shrink-0"
                :class="getSecretVisualMeta(item).badgeClass"
              >
                <AppIcon :name="getSecretVisualMeta(item).icon" :size="18" />
              </span>
              <span
                class="text-[13px] font-medium truncate"
                :class="idx === selectedIndex ? 'text-on-surface-active' : 'text-on-surface'"
              >
                <template v-for="(part, pIdx) in highlightTitle(item.title, query)" :key="pIdx">
                  <mark v-if="part.match" class="bg-transparent text-accent font-semibold">{{ part.text }}</mark>
                  <span v-else>{{ part.text }}</span>
                </template>
              </span>
            </div>

            <div v-if="!inspectorOpen" class="flex items-center gap-2 shrink-0 ml-3">
              <span
                v-if="item.fieldCount >= 2"
                class="font-mono text-[10px] font-medium px-1.5 py-0.5 rounded-sm bg-accent/15 text-accent border border-accent/30"
              >
                {{ item.fieldCount }} trường
              </span>
              <span
                v-for="tag in item.tags"
                :key="tag"
                class="font-mono text-[11px] font-medium px-2 py-0.5 rounded-sm"
                :class="idx === selectedIndex ? 'bg-surface-elevated text-on-surface-subtle border border-outline' : 'bg-surface-subtle text-on-surface-muted'"
              >
                {{ tag }}
              </span>
              <button
                v-if="!selectMode && idx === selectedIndex"
                type="button"
                class="font-mono text-[10px] font-medium px-2 py-0.5 rounded-sm bg-surface-elevated text-on-surface border border-accent/40 hover:bg-accent/20 hover:border-accent ml-1 cursor-pointer transition-colors duration-fast ease-out"
                @click.stop="handlePrimaryAction(item)"
              >
                {{ item.fieldCount >= 2 ? '↵ Chọn trường' : '↵ Copy' }}
              </button>
            </div>
          </li>
        </ul>

        <div v-else class="h-full flex flex-col items-center justify-center gap-3 text-center px-6">
          <div class="w-10 h-10 rounded-md bg-surface-elevated border border-outline flex items-center justify-center text-on-surface-muted">
            <AppIcon name="search_off" :size="20" />
          </div>
          <p class="text-[13px] font-medium text-on-surface-subtle">
            Không tìm thấy. Nhấn
            <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface">Ctrl+N</kbd>
            để tạo mới.
          </p>
        </div>
      </div>

      <QuickInspectorPane
        v-if="inspectorOpen && activeItem"
        :secret="activeItem"
        @copy-full="(item) => emit('copyFullFromInspector', item.id)"
        @copy-line="(val) => emit('copyLine', val)"
        @edit="(item) => emit('edit', item.id)"
      />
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

    <footer
      v-if="selectMode"
      class="h-10 shrink-0 px-4 border-t border-outline-subtle bg-surface-elevated/80 flex items-center justify-between text-[12px]"
    >
      <div class="flex items-center gap-3">
        <span class="font-mono text-[11px] text-on-surface">
          Đã chọn {{ selectedCount }}/{{ filteredItems.length }}
        </span>
        <button
          type="button"
          class="text-[11px] text-accent hover:underline"
          @click="toggleSelectAllFiltered"
        >
          {{ allFilteredSelected ? 'Bỏ chọn tất cả' : 'Chọn tất cả' }}
        </button>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="h-7 inline-flex items-center gap-1 px-2.5 rounded-[6px] bg-surface-subtle border border-outline text-on-surface-subtle hover:text-on-surface text-[11px] transition-colors duration-fast"
          @click="exitSelectMode"
        >
          <kbd class="font-mono text-[10px] text-on-surface-muted">Esc</kbd>
          <span>Hủy</span>
        </button>
        <button
          type="button"
          :disabled="selectedCount === 0"
          class="h-7 inline-flex items-center gap-1.5 px-3 rounded-[6px] text-[11px] font-medium transition-colors duration-fast disabled:opacity-40 disabled:cursor-not-allowed"
          :class="
            confirmBulkDelete
              ? 'bg-error text-on-primary hover:opacity-90'
              : 'bg-error/15 text-error border border-error/40 hover:bg-error/25'
          "
          @click="handleBulkDeleteClick"
        >
          <AppIcon name="delete" :size="14" />
          <span>
            {{
              confirmBulkDelete
                ? `Xác nhận xóa ${selectedCount} mục?`
                : `Xóa (${selectedCount})`
            }}
          </span>
        </button>
      </div>
    </footer>

    <footer
      v-else
      class="h-8 shrink-0 px-4 border-t border-outline-subtle bg-surface-elevated/60 flex items-center justify-between text-[11px] text-on-surface-muted"
    >
      <div class="flex items-center gap-2">
        <span class="w-2 h-2 rounded-full bg-success" aria-hidden="true" />
        <span>{{ filteredItems.length }} secrets</span>
      </div>

      <div class="flex items-center gap-2.5">
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">↑↓</kbd>
          <span>Chọn</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">↵</kbd>
          <span>Copy</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Tab</kbd>
          <span :class="inspectorOpen ? 'text-on-surface' : ''">
            {{ inspectorOpen ? 'Đóng xem nhanh' : 'Xem nhanh' }}
          </span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Ctrl+E</kbd>
          <span>Sửa</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Ctrl+,</kbd>
          <span>Cài đặt</span>
        </span>
        <span class="inline-flex items-center gap-1">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Ctrl+L</kbd>
          <span>Khóa</span>
        </span>
      </div>
    </footer>
  </div>
</template>
