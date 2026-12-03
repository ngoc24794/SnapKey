<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from 'vue';
import type { SecretDetail, SecretType } from '../types';
import { SECRET_TYPE_OPTIONS } from './typeBadges';

const props = defineProps<{
  mode: 'create' | 'edit';
  initialSecret: SecretDetail | null;
  saving: boolean;
  error: string | null;
}>();

const emit = defineEmits<{
  save: [
    payload: {
      title: string;
      tags: string[];
      secretType: SecretType;
      secret: string;
    },
  ];
  delete: [id: string];
  cancel: [];
}>();

const title = ref('');
const tagsInput = ref('');
const secretType = ref<SecretType>('password');
const secret = ref('');
const confirmDelete = ref(false);
const localError = ref<string | null>(null);
const titleInput = ref<HTMLInputElement | null>(null);

function syncFromProps(): void {
  confirmDelete.value = false;
  localError.value = null;
  if (props.mode === 'edit' && props.initialSecret) {
    title.value = props.initialSecret.title;
    tagsInput.value = props.initialSecret.tags.join(', ');
    secretType.value = props.initialSecret.secretType;
    secret.value = props.initialSecret.secret;
  } else {
    title.value = '';
    tagsInput.value = '';
    secretType.value = 'password';
    secret.value = '';
  }
}

function focusInput(): void {
  nextTick(() => {
    titleInput.value?.focus();
  });
}

function handleSubmit(): void {
  localError.value = null;
  const trimmedTitle = title.value.trim();
  if (!trimmedTitle) {
    localError.value = 'Title is required.';
    focusInput();
    return;
  }
  if (!secret.value) {
    localError.value = 'Secret content is required.';
    return;
  }
  const tags = tagsInput.value
    .split(',')
    .map((tag) => tag.trim())
    .filter(Boolean);

  emit('save', {
    title: trimmedTitle,
    tags,
    secretType: secretType.value,
    secret: secret.value,
  });
}

function handleDeleteClick(): void {
  if (!props.initialSecret) {
    return;
  }
  if (!confirmDelete.value) {
    confirmDelete.value = true;
    return;
  }
  emit('delete', props.initialSecret.id);
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    event.preventDefault();
    emit('cancel');
    return;
  }
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
    event.preventDefault();
    handleSubmit();
  }
}

watch(
  () => [props.mode, props.initialSecret],
  () => {
    syncFromProps();
    focusInput();
  },
  { immediate: true },
);

onMounted(() => {
  focusInput();
});

defineExpose({ focusInput });
</script>

<template>
  <form class="flex h-full flex-col" @submit.prevent="handleSubmit" @keydown="handleKeydown">
    <div class="flex items-center justify-between border-b border-slate-800/80 px-5 py-3">
      <div class="flex items-center gap-2">
        <span class="text-sm font-semibold text-slate-100">
          {{ mode === 'edit' ? 'Edit Secret' : 'New Secret' }}
        </span>
      </div>
      <div class="flex items-center gap-2">
        <template v-if="mode === 'edit' && initialSecret">
          <button
            v-if="!confirmDelete"
            type="button"
            :disabled="saving"
            class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-2.5 py-1 text-xs font-medium text-rose-300 transition hover:bg-rose-500/20 disabled:opacity-50"
            @click="handleDeleteClick"
          >
            Delete
          </button>
          <div v-else class="flex items-center gap-1.5">
            <span class="text-[11px] text-rose-300">Delete?</span>
            <button
              type="button"
              :disabled="saving"
              class="rounded-md bg-rose-500 px-2 py-0.5 text-[11px] font-medium text-white hover:bg-rose-400"
              @click="handleDeleteClick"
            >
              Yes
            </button>
            <button
              type="button"
              class="rounded-md border border-slate-700 bg-slate-800 px-2 py-0.5 text-[11px] text-slate-300 hover:bg-slate-700"
              @click="confirmDelete = false"
            >
              No
            </button>
          </div>
        </template>
        <button
          type="button"
          class="rounded-lg border border-slate-700/80 bg-slate-900 px-2.5 py-1 text-xs text-slate-300 transition hover:bg-slate-800"
          @click="emit('cancel')"
        >
          Cancel
        </button>
      </div>
    </div>

    <div class="flex-1 space-y-3 overflow-y-auto px-5 py-3.5">
      <div class="grid grid-cols-2 gap-3">
        <div>
          <label class="mb-1 block text-[11px] font-medium text-slate-400">Title</label>
          <input
            ref="titleInput"
            v-model="title"
            type="text"
            autocomplete="off"
            placeholder="e.g. Prod PostgreSQL - Cụm chính"
            class="w-full rounded-lg border border-slate-700/80 bg-slate-900/90 px-3 py-1.5 text-xs text-slate-100 placeholder-slate-500 outline-none transition focus:border-sky-400/70"
          />
        </div>

        <div>
          <label class="mb-1 block text-[11px] font-medium text-slate-400">
            Tags (comma-separated)
          </label>
          <input
            v-model="tagsInput"
            type="text"
            autocomplete="off"
            placeholder="prod, postgres, db"
            class="w-full rounded-lg border border-slate-700/80 bg-slate-900/90 px-3 py-1.5 text-xs text-slate-100 placeholder-slate-500 outline-none transition focus:border-sky-400/70"
          />
        </div>
      </div>

      <div>
        <label class="mb-1 block text-[11px] font-medium text-slate-400">Type</label>
        <div class="grid grid-cols-4 gap-1.5">
          <button
            v-for="option in SECRET_TYPE_OPTIONS"
            :key="option.value"
            type="button"
            class="rounded-lg border px-2 py-1.5 text-xs font-medium transition"
            :class="
              secretType === option.value
                ? option.badgeClass
                : 'border-slate-800 bg-slate-900/70 text-slate-400 hover:border-slate-700 hover:text-slate-200'
            "
            @click="secretType = option.value"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <div class="flex flex-1 flex-col">
        <label class="mb-1 block text-[11px] font-medium text-slate-400">Secret Content</label>
        <textarea
          v-model="secret"
          rows="5"
          spellcheck="false"
          placeholder="Paste password, connection string, .env block, or note..."
          class="w-full resize-none rounded-lg border border-slate-700/80 bg-slate-900/90 px-3 py-2 font-mono text-xs text-slate-100 placeholder-slate-500 outline-none transition focus:border-sky-400/70"
        />
      </div>

      <p v-if="localError || error" class="text-xs font-medium text-rose-400">
        {{ localError || error }}
      </p>
    </div>

    <div
      class="flex items-center justify-between border-t border-slate-800/80 bg-slate-950/70 px-5 py-2 text-[11px] text-slate-400"
    >
      <div class="flex items-center gap-3">
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Ctrl+↵</kbd> Save</span>
        <span><kbd class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">Esc</kbd> Cancel</span>
      </div>
      <button
        type="submit"
        :disabled="saving"
        class="rounded-lg bg-sky-500 px-3.5 py-1 text-xs font-medium text-slate-950 transition hover:bg-sky-400 disabled:opacity-50"
      >
        {{ saving ? 'Saving...' : mode === 'edit' ? 'Update Secret' : 'Save Secret' }}
      </button>
    </div>
  </form>
</template>
