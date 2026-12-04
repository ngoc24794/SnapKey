<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { getSecret } from '../api';
import type { SecretSummary } from '../types';
import { formatRelativeTimeVi, getSecretVisualMeta } from '../utils/secretMeta';
import AppIcon from './AppIcon.vue';

interface EnvLine {
  key: string;
  value: string;
  hasEquals: boolean;
  raw: string;
}

const props = defineProps<{
  secret: SecretSummary;
}>();

const emit = defineEmits<{
  (e: 'copyFull', secret: SecretSummary): void;
  (e: 'copyLine', value: string): void;
  (e: 'edit', secret: SecretSummary): void;
}>();

const revealed = ref(false);
const loadingSecret = ref(false);
const plaintext = ref<string | null>(null);
const loadError = ref<string | null>(null);

const meta = computed(() => getSecretVisualMeta(props.secret));
const updatedLabel = computed(() => `Cập nhật: ${formatRelativeTimeVi(props.secret.updatedAt)}`);

const envLines = computed<EnvLine[]>(() => {
  if (!plaintext.value || props.secret.secretType !== 'env') {
    return [];
  }
  return plaintext.value
    .split(/\r?\n/)
    .filter((line) => line.length > 0)
    .map((line) => {
      const eqIdx = line.indexOf('=');
      if (eqIdx === -1) {
        return { key: '', value: '', hasEquals: false, raw: line };
      }
      return {
        key: line.slice(0, eqIdx),
        value: line.slice(eqIdx + 1),
        hasEquals: true,
        raw: line,
      };
    });
});

watch(
  () => props.secret.id,
  () => {
    revealed.value = false;
    plaintext.value = null;
    loadError.value = null;
    loadingSecret.value = false;
  },
);

async function toggleReveal(): Promise<void> {
  if (revealed.value) {
    revealed.value = false;
    plaintext.value = null;
    loadError.value = null;
    return;
  }

  loadingSecret.value = true;
  loadError.value = null;
  try {
    const detail = await getSecret(props.secret.id);
    plaintext.value = detail.secret;
    revealed.value = true;
  } catch (err) {
    loadError.value = err instanceof Error ? err.message : String(err);
  } finally {
    loadingSecret.value = false;
  }
}
</script>

<template>
  <aside
    aria-label="Xem nhanh Secret"
    class="flex-1 min-w-0 bg-surface-elevated border-l border-outline-subtle p-3 flex flex-col justify-between gap-3"
  >
    <div class="flex flex-col gap-2">
      <div class="flex items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-medium px-2 py-0.5 rounded-sm" :class="meta.badgeClass">
          {{ meta.shortLabel }}
        </span>
        <span class="text-[11px] font-medium text-on-surface-muted truncate">
          {{ updatedLabel }}
        </span>
      </div>

      <h2 class="text-[15px] font-semibold text-on-surface leading-snug line-clamp-2">
        {{ secret.title }}
      </h2>

      <div v-if="secret.tags.length > 0" class="flex flex-wrap items-center gap-1">
        <span
          v-for="tag in secret.tags"
          :key="tag"
          class="font-mono text-[11px] font-medium px-2 py-0.5 rounded-sm bg-surface text-on-surface-subtle border border-outline"
        >
          {{ tag }}
        </span>
      </div>
    </div>

    <div class="flex-1 min-h-0 flex flex-col gap-1">
      <div class="flex items-center justify-between">
        <span class="text-[11px] font-medium text-on-surface-muted">Giá trị Secret</span>
        <button
          type="button"
          :disabled="loadingSecret"
          class="inline-flex items-center gap-1 px-2 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle hover:text-on-surface text-[11px] font-medium transition-colors duration-fast ease-out disabled:opacity-50"
          @click="toggleReveal"
        >
          <AppIcon :name="revealed ? 'visibility_off' : 'visibility'" :size="14" />
          <span>{{ loadingSecret ? 'Đang tải...' : revealed ? 'Ẩn' : 'Hiện' }}</span>
        </button>
      </div>

      <div class="flex-1 overflow-y-auto palette-scroll rounded-[6px] bg-surface border border-outline p-2 font-mono text-[11px] text-on-surface">
        <div v-if="loadError" class="h-full flex items-center justify-center text-error text-center px-2">
          {{ loadError }}
        </div>

        <div
          v-else-if="!revealed"
          class="h-full flex items-center justify-center text-on-surface-muted tracking-widest select-none"
        >
          ••••••••••••••••••••••••
        </div>

        <div v-else-if="secret.secretType === 'env'" class="flex flex-col gap-1">
          <div
            v-for="(line, idx) in envLines"
            :key="idx"
            class="group flex items-center justify-between gap-1 px-1 py-0.5 rounded-sm hover:bg-surface-elevated"
          >
            <div class="truncate">
              <template v-if="line.hasEquals">
                <span class="text-type-env">{{ line.key }}</span>
                <span class="text-on-surface-muted">=</span>
                <span class="text-on-surface">{{ line.value }}</span>
              </template>
              <span v-else class="text-on-surface">{{ line.raw }}</span>
            </div>
            <button
              v-if="line.hasEquals"
              type="button"
              aria-label="Copy dòng"
              class="opacity-0 group-hover:opacity-100 text-on-surface-muted hover:text-on-surface shrink-0 transition-opacity duration-fast"
              @click="emit('copyLine', line.value)"
            >
              <AppIcon name="content_copy" :size="14" />
            </button>
          </div>
        </div>

        <div v-else class="break-all leading-relaxed text-on-surface whitespace-pre-wrap">
          {{ plaintext }}
        </div>
      </div>
    </div>

    <div class="flex items-center gap-2 pt-1">
      <button
        type="button"
        class="flex-1 h-8 inline-flex items-center justify-center gap-2 px-3 rounded-[6px] bg-primary text-on-primary text-[12px] font-medium hover:opacity-90 transition-opacity duration-fast ease-out"
        @click="emit('copyFull', secret)"
      >
        <span>Copy toàn bộ</span>
        <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface/30 text-on-primary">↵</kbd>
      </button>
      <button
        type="button"
        class="h-8 inline-flex items-center justify-center gap-1 px-3 rounded-[6px] bg-surface-subtle border border-outline text-on-surface text-[12px] hover:bg-surface-active transition-colors duration-fast ease-out"
        @click="emit('edit', secret)"
      >
        <span>Sửa</span>
        <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface-muted">Ctrl+E</kbd>
      </button>
    </div>
  </aside>
</template>
