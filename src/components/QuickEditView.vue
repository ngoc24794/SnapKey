<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import type { CreateSecretInput, SecretDetail, UpdateSecretInput } from '../types';
import { isSensitiveFieldKey, parseSecretFields } from '../utils/secretFields';
import AppIcon from './AppIcon.vue';

interface EditableFieldRow {
  id: number;
  key: string;
  value: string;
  masked: boolean;
}

const props = defineProps<{
  mode: 'create' | 'edit';
  initialSecret: SecretDetail | null;
  saving?: boolean;
  error?: string | null;
}>();

const emit = defineEmits<{
  (e: 'saveCreate', input: CreateSecretInput): void;
  (e: 'saveUpdate', input: UpdateSecretInput): void;
  (e: 'delete', id: string): void;
  (e: 'cancel'): void;
}>();

const isEdit = computed(() => props.mode === 'edit' && Boolean(props.initialSecret?.id));

const title = ref(props.initialSecret?.title ?? '');
const tagsText = ref((props.initialSecret?.tags ?? []).join(', '));
const secret = ref(props.initialSecret?.secret ?? '');
const isMasked = ref(props.mode === 'edit');
const confirmDelete = ref(false);
const localError = ref<string | null>(null);
const titleInputRef = ref<HTMLInputElement | null>(null);
const contentInputRef = ref<HTMLTextAreaElement | null>(null);
const fieldKeyRefs = ref<Array<HTMLInputElement | null>>([]);
const fieldValueRefs = ref<Array<HTMLInputElement | null>>([]);

let rowIdSeq = 1;
let deleteResetTimer: ReturnType<typeof setTimeout> | null = null;

function createRow(key = '', value = '', forceMask?: boolean): EditableFieldRow {
  const masked = forceMask !== undefined ? forceMask : isSensitiveFieldKey(key);
  return {
    id: rowIdSeq++,
    key,
    value,
    masked,
  };
}

const initialParsed = parseSecretFields(props.initialSecret?.secret ?? '');
const inputMode = ref<'text' | 'fields'>(initialParsed.length >= 2 ? 'fields' : 'text');
const fieldRows = ref<EditableFieldRow[]>(
  initialParsed.length >= 2
    ? initialParsed.map((f) => createRow(f.key, f.value, f.sensitive))
    : [createRow('user', '', false), createRow('pass', '', true)],
);

function serializeRows(rows: EditableFieldRow[]): string {
  return rows
    .filter((r) => r.key.trim() && r.value.trim())
    .map((r) => `${r.key.trim()}: ${r.value.trim()}`)
    .join('\n');
}

const effectiveSecret = computed(() =>
  inputMode.value === 'fields' ? serializeRows(fieldRows.value) : secret.value,
);

const parsedFields = computed(() => parseSecretFields(effectiveSecret.value));
const parsedFieldPreview = computed(() => {
  const keys = parsedFields.value.slice(0, 3).map((f) => f.key);
  const suffix = parsedFields.value.length > 3 ? ', ...' : '';
  return `${keys.join(', ')}${suffix}`;
});

const canSave = computed(
  () => Boolean(title.value.trim() && effectiveSecret.value.trim()) && !props.saving,
);

function focusInput(): void {
  titleInputRef.value?.focus();
}

function focusFieldValue(index: number): void {
  nextTick(() => {
    fieldValueRefs.value[index]?.focus();
  });
}

function focusFieldKey(index: number): void {
  nextTick(() => {
    fieldKeyRefs.value[index]?.focus();
  });
}

function switchToFieldsMode(): void {
  if (inputMode.value === 'fields') return;
  localError.value = null;
  const parsed = parseSecretFields(secret.value);
  if (parsed.length >= 2) {
    fieldRows.value = parsed.map((f) => createRow(f.key, f.value, f.sensitive));
  } else if (!secret.value.trim()) {
    fieldRows.value = [createRow('user', '', false), createRow('pass', '', true)];
  } else {
    fieldRows.value = [createRow('value', secret.value.trim(), false), createRow('', '', false)];
  }
  inputMode.value = 'fields';
  focusFieldValue(0);
}

function switchToTextMode(): void {
  if (inputMode.value === 'text') return;
  localError.value = null;
  const serialized = serializeRows(fieldRows.value);
  if (serialized) {
    secret.value = serialized;
  }
  inputMode.value = 'text';
  nextTick(() => {
    contentInputRef.value?.focus();
  });
}

function applyPresetFields(keys: string[]): void {
  localError.value = null;
  fieldRows.value = keys.map((k) => createRow(k, '', isSensitiveFieldKey(k)));
  inputMode.value = 'fields';
  focusFieldValue(0);
}

function addFieldRow(): void {
  fieldRows.value = [...fieldRows.value, createRow('', '', false)];
  focusFieldKey(fieldRows.value.length - 1);
}

function removeFieldRow(index: number): void {
  if (fieldRows.value.length <= 1) return;
  fieldRows.value = fieldRows.value.filter((_, idx) => idx !== index);
}

function handleFieldKeyInput(row: EditableFieldRow): void {
  if (!row.value) {
    row.masked = isSensitiveFieldKey(row.key);
  }
}

function handleValueEnter(index: number, e: KeyboardEvent): void {
  if (e.ctrlKey || e.metaKey) return;
  e.preventDefault();
  if (index + 1 < fieldRows.value.length) {
    focusFieldValue(index + 1);
  } else {
    addFieldRow();
  }
}

function handleSave(): void {
  localError.value = null;
  if (!title.value.trim()) {
    localError.value = 'Vui lòng nhập tiêu đề.';
    focusInput();
    return;
  }
  const finalSecret = effectiveSecret.value;
  if (!finalSecret.trim()) {
    localError.value = 'Vui lòng nhập ít nhất một trường hoặc nội dung secret.';
    return;
  }
  if (inputMode.value === 'fields') {
    const filledRows = fieldRows.value.filter((r) => r.key.trim() || r.value.trim());
    const hasIncomplete = filledRows.some((r) => !r.key.trim() || !r.value.trim());
    if (hasIncomplete) {
      localError.value = 'Mỗi dòng cần nhập đủ cả tên trường và giá trị.';
      return;
    }
  }

  const tags = tagsText.value
    .split(',')
    .map((t) => t.trim())
    .filter(Boolean);

  if (isEdit.value && props.initialSecret) {
    emit('saveUpdate', {
      id: props.initialSecret.id,
      title: title.value.trim(),
      tags,
      secret: finalSecret,
    });
  } else {
    emit('saveCreate', {
      title: title.value.trim(),
      tags,
      secret: finalSecret,
    });
  }
}

function handleDeleteClick(): void {
  if (!isEdit.value || !props.initialSecret) return;
  if (!confirmDelete.value) {
    confirmDelete.value = true;
    deleteResetTimer = setTimeout(() => {
      confirmDelete.value = false;
    }, 3000);
    return;
  }
  if (deleteResetTimer) {
    clearTimeout(deleteResetTimer);
  }
  emit('delete', props.initialSecret.id);
}

function handleKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault();
    emit('cancel');
  } else if (e.ctrlKey && e.key === 'Enter') {
    e.preventDefault();
    handleSave();
  } else if (e.ctrlKey && e.key.toLowerCase() === 't') {
    e.preventDefault();
    if (inputMode.value === 'text') {
      switchToFieldsMode();
    } else {
      switchToTextMode();
    }
  }
}

onMounted(() => {
  focusInput();
  window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
  if (deleteResetTimer) {
    clearTimeout(deleteResetTimer);
  }
  window.removeEventListener('keydown', handleKeydown);
});

defineExpose({ focusInput });
</script>

<template>
  <div class="w-full h-full flex flex-col bg-surface text-on-surface overflow-hidden">
    <header class="h-12 shrink-0 px-4 border-b border-outline-subtle flex items-center justify-between bg-surface">
      <div class="flex items-center gap-2">
        <button
          type="button"
          aria-label="Quay lại danh sách"
          class="inline-flex items-center gap-1 px-2 py-1 rounded-[6px] text-on-surface-subtle hover:text-on-surface hover:bg-surface-subtle transition-colors duration-fast ease-out"
          @click="emit('cancel')"
        >
          <AppIcon name="arrow_back" :size="18" />
          <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-elevated border border-outline text-on-surface-muted">Esc</kbd>
        </button>
        <h1 class="text-[15px] font-semibold tracking-[-0.1px] text-on-surface">
          {{ isEdit ? 'Chỉnh sửa Secret' : 'Thêm Secret mới' }}
        </h1>
      </div>
      <span class="font-mono text-[11px] font-medium text-on-surface-muted">Local Encrypted · Auto-type</span>
    </header>

    <form class="flex-1 px-4 py-3 flex flex-col gap-3 min-h-0 overflow-hidden" @submit.prevent="handleSave">
      <div class="grid grid-cols-12 gap-3 shrink-0">
        <label class="col-span-7 flex flex-col gap-1">
          <span class="text-[11px] font-medium tracking-[0.2px] text-on-surface-subtle">Tiêu đề</span>
          <input
            ref="titleInputRef"
            v-model="title"
            type="text"
            placeholder="Ví dụ: VPN FortiGate - Dev"
            class="h-9 px-3 rounded-[6px] bg-surface-elevated border border-outline text-[13px] font-medium text-on-surface placeholder:text-on-surface-muted focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors duration-fast ease-out"
          />
        </label>

        <label class="col-span-5 flex flex-col gap-1">
          <span class="text-[11px] font-medium tracking-[0.2px] text-on-surface-subtle">Tags (phân cách bởi dấu phẩy)</span>
          <input
            v-model="tagsText"
            type="text"
            placeholder="vpn, dev, network"
            class="h-9 px-3 rounded-[6px] bg-surface-elevated border border-outline font-mono text-[11px] font-medium text-on-surface placeholder:text-on-surface-muted focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors duration-fast ease-out"
          />
        </label>
      </div>

      <div class="flex-1 flex flex-col gap-1.5 min-h-0">
        <div class="flex items-center justify-between gap-2 shrink-0">
          <div class="flex items-center gap-2 min-w-0">
            <div
              role="tablist"
              aria-label="Chế độ nhập liệu"
              class="inline-flex items-center p-0.5 rounded-[6px] bg-surface-elevated border border-outline"
            >
              <button
                type="button"
                role="tab"
                :aria-selected="inputMode === 'text'"
                class="h-6 px-2 rounded-[4px] text-[11px] font-medium transition-colors duration-fast"
                :class="
                  inputMode === 'text'
                    ? 'bg-surface-active text-on-surface-active border border-accent/40'
                    : 'text-on-surface-subtle hover:text-on-surface'
                "
                @click="switchToTextMode"
              >
                Text
              </button>
              <button
                type="button"
                role="tab"
                :aria-selected="inputMode === 'fields'"
                class="h-6 px-2 rounded-[4px] text-[11px] font-medium transition-colors duration-fast"
                :class="
                  inputMode === 'fields'
                    ? 'bg-surface-active text-on-surface-active border border-accent/40'
                    : 'text-on-surface-subtle hover:text-on-surface'
                "
                @click="switchToFieldsMode"
              >
                Các trường
              </button>
            </div>

            <span
              v-if="parsedFields.length >= 2"
              class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded-sm bg-success/15 text-success font-mono text-[10px] font-medium truncate"
            >
              ✓ {{ parsedFields.length }} trường ({{ parsedFieldPreview }})
            </span>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <button
              type="button"
              class="px-2 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle hover:text-on-surface hover:border-accent/50 font-mono text-[10px] transition-colors duration-fast"
              @click="applyPresetFields(['user', 'pass'])"
            >
              + User/Pass
            </button>
            <button
              type="button"
              class="px-2 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle hover:text-on-surface hover:border-accent/50 font-mono text-[10px] transition-colors duration-fast"
              @click="applyPresetFields(['host', 'user', 'pass'])"
            >
              + Server
            </button>
            <button
              v-if="inputMode === 'text'"
              type="button"
              class="inline-flex items-center gap-1 px-2 py-0.5 rounded-sm bg-surface-subtle text-on-surface-subtle hover:text-on-surface text-[11px] font-medium transition-colors duration-fast ease-out"
              @click="isMasked = !isMasked"
            >
              <AppIcon :name="isMasked ? 'visibility' : 'visibility_off'" :size="14" />
              <span>{{ isMasked ? 'Hiện' : 'Ẩn' }}</span>
            </button>
          </div>
        </div>

        <textarea
          v-if="inputMode === 'text'"
          id="field-content"
          ref="contentInputRef"
          v-model="secret"
          rows="4"
          placeholder="Nhập mật khẩu, connection string, hoặc dán nhiều trường dạng key: value..."
          class="flex-1 w-full p-3 rounded-[6px] bg-surface-elevated border border-outline font-mono text-[13px] leading-5 text-on-surface placeholder:text-on-surface-muted focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent resize-none transition-colors duration-fast ease-out"
          :class="{ 'secret-masked': isMasked }"
        />

        <div
          v-else
          class="flex-1 min-h-0 overflow-y-auto palette-scroll rounded-[6px] bg-surface-elevated border border-outline p-2 flex flex-col gap-1.5"
        >
          <div
            v-for="(row, idx) in fieldRows"
            :key="row.id"
            class="flex items-center gap-1.5"
          >
            <input
              :ref="(el) => { fieldKeyRefs[idx] = el as HTMLInputElement | null; }"
              v-model="row.key"
              type="text"
              placeholder="Tên trường"
              class="w-[132px] h-8 px-2.5 rounded-[5px] bg-surface border border-outline font-mono text-[12px] text-on-surface-subtle placeholder:text-on-surface-muted focus:outline-none focus:border-accent focus:text-on-surface transition-colors duration-fast shrink-0"
              @input="handleFieldKeyInput(row)"
            />

            <div class="relative flex-1 min-w-0 flex items-center">
              <input
                :ref="(el) => { fieldValueRefs[idx] = el as HTMLInputElement | null; }"
                v-model="row.value"
                :type="row.masked ? 'password' : 'text'"
                placeholder="Nhập giá trị..."
                class="w-full h-8 pl-2.5 pr-8 rounded-[5px] bg-surface border border-outline font-mono text-[12px] text-on-surface placeholder:text-on-surface-muted focus:outline-none focus:border-accent transition-colors duration-fast"
                @keydown.enter="handleValueEnter(idx, $event)"
              />
              <button
                type="button"
                :aria-label="row.masked ? 'Hiện giá trị' : 'Ẩn giá trị'"
                class="absolute right-1 w-6 h-6 rounded flex items-center justify-center text-on-surface-muted hover:text-on-surface transition-colors duration-fast"
                @click="row.masked = !row.masked"
              >
                <AppIcon :name="row.masked ? 'visibility' : 'visibility_off'" :size="14" />
              </button>
            </div>

            <button
              type="button"
              :disabled="fieldRows.length <= 1"
              aria-label="Xóa trường"
              class="w-7 h-8 rounded-[5px] flex items-center justify-center text-on-surface-muted hover:text-error hover:bg-error/10 transition-colors duration-fast disabled:opacity-30 disabled:pointer-events-none shrink-0"
              @click="removeFieldRow(idx)"
            >
              <AppIcon name="delete" :size="14" />
            </button>
          </div>

          <button
            type="button"
            class="mt-0.5 h-7 px-2.5 rounded-[5px] border border-dashed border-outline text-on-surface-muted hover:text-on-surface hover:border-accent/50 inline-flex items-center justify-center gap-1 text-[11px] font-medium transition-colors duration-fast shrink-0"
            @click="addFieldRow"
          >
            <AppIcon name="add" :size="14" />
            <span>Thêm trường</span>
          </button>
        </div>
      </div>

      <div v-if="localError || error" role="alert" class="flex items-center gap-1 text-error text-[12px] shrink-0">
        <AppIcon name="error" :size="14" />
        <span>{{ localError || error }}</span>
      </div>
    </form>

    <footer class="h-12 shrink-0 px-4 border-t border-outline-subtle bg-surface-elevated/60 flex items-center justify-between">
      <div>
        <button
          v-if="isEdit"
          type="button"
          :disabled="saving"
          class="h-8 inline-flex items-center gap-1 px-3 rounded-[6px] text-[12px] font-medium transition-colors duration-fast ease-out disabled:opacity-50"
          :class="confirmDelete ? 'bg-error text-on-primary hover:opacity-90' : 'bg-surface text-error border border-error/40 hover:bg-error/15'"
          @click="handleDeleteClick"
        >
          <AppIcon name="delete" :size="15" />
          <span>{{ confirmDelete ? 'Xác nhận xóa?' : 'Xóa' }}</span>
        </button>
        <span v-else class="inline-flex items-center gap-1 text-[11px] text-on-surface-muted">
          <kbd class="font-mono text-[10px] px-1 py-0.5 rounded-sm bg-surface-subtle border border-outline text-on-surface-subtle">Ctrl+T</kbd>
          <span>Đổi Text / Trường</span>
        </span>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="h-8 inline-flex items-center gap-1 px-3 rounded-[6px] bg-surface-subtle text-on-surface border border-outline text-[12px] hover:bg-surface-active transition-colors duration-fast ease-out"
          @click="emit('cancel')"
        >
          <kbd class="font-mono text-[10px] font-medium px-1 py-0.5 rounded-sm bg-surface-elevated text-on-surface-muted border border-outline">Esc</kbd>
          <span>Hủy</span>
        </button>

        <button
          type="button"
          :disabled="!canSave"
          class="h-8 inline-flex items-center gap-2 px-3 rounded-[6px] bg-primary text-on-primary text-[12px] font-medium hover:opacity-90 disabled:opacity-40 disabled:cursor-not-allowed transition-opacity duration-fast ease-out"
          @click="handleSave"
        >
          <span>{{ saving ? 'Đang lưu...' : 'Lưu' }}</span>
          <kbd class="font-mono text-[10px] font-medium px-1.5 py-0.5 rounded-sm bg-surface/30 text-on-primary">Ctrl+Enter</kbd>
        </button>
      </div>
    </footer>
  </div>
</template>
