<script setup lang="ts">
import { nextTick, onMounted, ref, toRef, watch } from 'vue';
import { useFuzzySearch } from '../composables/useFuzzySearch';
import type { SecretSummary } from '../types';
import { getSecretTypeMeta } from './typeBadges';

const props = defineProps<{
  secrets: SecretSummary[];
  isDev: boolean;
  seeding: boolean;
  error: string | null;
  toast: string | null;
}>();

const emit = defineEmits<{
  copy: [id: string];
  create: [];
  edit: [id: string];
  lock: [];
  seed: [];
  hide: [];
}>();

const query = ref('');
const selectedIndex = ref(0);
const searchInput = ref<HTMLInputElement | null>(null);
const itemRefs = ref<Array<HTMLElement | null>>([]);

const { results } = useFuzzySearch(toRef(props, 'secrets'), query);

function focusInput(): void {
  nextTick(() => {
    searchInput.value?.focus();
    searchInput.value?.select();
  });
}

function resetSearch(): void {
  query.value = '';
  selectedIndex.value = 0;
  focusInput();
}

function setItemRef(el: unknown, index: number): void {
  itemRefs.value[index] = el instanceof HTMLElement ? el : null;
}

function scrollSelectedIntoView(): void {
  nextTick(() => {
    const el = itemRefs.value[selectedIndex.value];
    el?.scrollIntoView({ block: 'nearest' });
  });
}

function moveSelection(delta: number): void {
  const len = results.value.length;
  if (len === 0) {
    return;
  }
  selectedIndex.value = (selectedIndex.value + delta + len) % len;
  scrollSelectedIntoView();
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === 'ArrowDown') {
    event.preventDefault();
    moveSelection(1);
    return;
  }
  if (event.key === 'ArrowUp') {
    event.preventDefault();
    moveSelection(-1);
    return;
  }
  if (event.key === 'Enter') {
    event.preventDefault();
    const selected = results.value[selectedIndex.value];
    if (selected) {
      emit('copy', selected.id);
    }
    return;
  }
  if (event.key === 'Escape') {
    event.preventDefault();
    if (query.value.length > 0) {
      query.value = '';
      selectedIndex.value = 0;
    } else {
      emit('hide');
    }
    return;
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'n') {
    event.preventDefault();
    emit('create');
    return;
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'e') {
    event.preventDefault();
    const selected = results.value[selectedIndex.value];
    if (selected) {
      emit('edit', selected.id);
    }
    return;
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'l') {
    event.preventDefault();
    emit('lock');
  }
}

watch(results, (next) => {
  if (next.length === 0) {
    selectedIndex.value = 0;
  } else if (selectedIndex.value >= next.length) {
    selectedIndex.value = 0;
  }
  scrollSelectedIntoView();
});

watch(query, () => {
  selectedIndex.value = 0;
});

onMounted(() => {
  focusInput();
});

defineExpose({ focusInput, resetSearch });
</script>

<template>
  <div class="flex h-full flex-col" @keydown="handleKeydown">
    <div class="flex items-center gap-3 border-b border-slate-800/80 px-4 py-3">
      <svg
        class="h-4 w-4 shrink-0 text-sky-400"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
      >
        <circle cx="11" cy="11" r="8" />
        <path d="m21 21-4.3-4.3" />
      </svg>

      <input
        ref="searchInput"
        v-model="query"
        type="text"
        autocomplete="off"
        spellcheck="false"
        placeholder="Search secrets, tags, environments..."
        class="min-w-0 flex-1 bg-transparent text-sm text-slate-100 placeholder-slate-500 outline-none"
      />

      <button
        v-if="isDev"
        type="button"
        :disabled="seeding"
        class="shrink-0 rounded-lg border border-amber-500/30 bg-amber-500/10 px-2.5 py-1 text-[11px] font-medium text-amber-300 transition hover:bg-amber-500/20 disabled:opacity-50"
        @click="emit('seed')"
      >
        {{ seeding ? 'Seeding...' : 'Seed Sample Data' }}
      </button>

      <span
        class="shrink-0 rounded-md border border-slate-800 bg-slate-900/90 px-2 py-0.5 text-[10px] font-semibold tracking-wide text-slate-400"
      >
        SnapKey
      </span>
    </div>

    <div
      v-if="error || toast"
      class="border-b border-slate-800/60 px-4 py-1.5 text-xs"
      :class="error ? 'bg-rose-500/10 text-rose-300' : 'bg-emerald-500/10 text-emerald-300'"
    >
      {{ error || toast }}
    </div>

    <div class="flex-1 overflow-y-auto px-2.5 py-2">
      <div
        v-if="secrets.length === 0"
        class="flex h-full flex-col items-center justify-center gap-3 text-center"
      >
        <p class="text-sm text-slate-400">Your vault is empty.</p>
        <div class="flex items-center gap-2">
          <button
            type="button"
            class="rounded-lg bg-sky-500 px-3 py-1.5 text-xs font-medium text-slate-950 transition hover:bg-sky-400"
            @click="emit('create')"
          >
            New Secret (Ctrl+N)
          </button>
          <button
            v-if="isDev"
            type="button"
            :disabled="seeding"
            class="rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-1.5 text-xs font-medium text-amber-300 transition hover:bg-amber-500/20 disabled:opacity-50"
            @click="emit('seed')"
          >
            {{ seeding ? 'Seeding...' : 'Seed Sample Data' }}
          </button>
        </div>
      </div>

      <div
        v-else-if="results.length === 0"
        class="flex h-full flex-col items-center justify-center text-center"
      >
        <p class="text-sm text-slate-400">No secrets match "{{ query }}"</p>
        <p class="mt-1 text-xs text-slate-500">Try fewer keywords or press Esc to clear.</p>
      </div>

      <div v-else class="space-y-1">
        <div
          v-for="(item, index) in results"
          :key="item.id"
          :ref="(el) => setItemRef(el, index)"
          role="button"
          tabindex="-1"
          class="group flex cursor-pointer items-center justify-between gap-3 rounded-xl border px-3 py-2.5 transition"
          :class="
            index === selectedIndex
              ? 'border-sky-400/40 bg-sky-500/15 text-slate-50'
              : 'border-transparent text-slate-300 hover:bg-slate-800/50'
          "
          @mouseenter="selectedIndex = index"
          @click="emit('copy', item.id)"
        >
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-2">
              <span class="truncate text-sm font-medium">{{ item.title }}</span>
              <span
                class="shrink-0 rounded-md border px-1.5 py-0.5 text-[10px] font-medium"
                :class="getSecretTypeMeta(item.secretType).badgeClass"
              >
                {{ getSecretTypeMeta(item.secretType).label }}
              </span>
            </div>

            <div v-if="item.tags.length > 0" class="mt-1 flex flex-wrap items-center gap-1">
              <span
                v-for="tag in item.tags.slice(0, 5)"
                :key="tag"
                class="rounded bg-slate-800/90 px-1.5 py-0.5 text-[10px] text-slate-400"
              >
                #{{ tag }}
              </span>
            </div>
          </div>

          <div class="flex shrink-0 items-center gap-1.5">
            <button
              type="button"
              title="Edit secret (Ctrl+E)"
              class="rounded-lg border border-slate-700/70 bg-slate-900/80 px-2 py-1 text-[11px] text-slate-300 opacity-0 transition hover:border-slate-600 hover:text-white group-hover:opacity-100"
              :class="{ 'opacity-100': index === selectedIndex }"
              @click.stop="emit('edit', item.id)"
            >
              Edit
            </button>
          </div>
        </div>
      </div>
    </div>

    <div
      class="flex flex-wrap items-center justify-between gap-2 border-t border-slate-800/80 bg-slate-950/70 px-4 py-2 text-[11px] text-slate-400"
    >
      <div class="flex flex-wrap items-center gap-3">
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">↑↓</kbd> Navigate</span>
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">↵</kbd> Copy & Hide</span>
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Ctrl+N</kbd> New</span>
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Ctrl+E</kbd> Edit</span>
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Ctrl+L</kbd> Lock</span>
      </div>
      <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Esc</kbd> Hide</span>
    </div>
  </div>
</template>
