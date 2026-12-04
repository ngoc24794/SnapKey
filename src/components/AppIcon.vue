<script setup lang="ts">
export type IconName =
  | 'key_vertical'
  | 'search'
  | 'search_off'
  | 'add'
  | 'database'
  | 'key'
  | 'code_blocks'
  | 'description'
  | 'visibility'
  | 'visibility_off'
  | 'error'
  | 'check_circle'
  | 'arrow_back'
  | 'delete'
  | 'tune'
  | 'shield_lock'
  | 'chevron_right'
  | 'folder_open'
  | 'cloud_download'
  | 'download'
  | 'restore_page'
  | 'upload_file'
  | 'warning'
  | 'info'
  | 'content_copy'
  | 'settings'
  | 'checklist'
  | 'check'
  | 'terminal'
  | 'vpn_lock'
  | 'bolt'
  | 'api_key'
  | 'account'
  | 'certificate'
  | 'globe'
  | 'mail';

withDefaults(
  defineProps<{
    name: IconName;
    size?: number;
  }>(),
  {
    size: 18,
  },
);
</script>

<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.85"
    stroke-linecap="round"
    stroke-linejoin="round"
    class="inline-block shrink-0"
    aria-hidden="true"
  >
    <template v-if="name === 'key_vertical'">
      <circle cx="12" cy="7.5" r="3.5" />
      <path d="M12 11v9" />
      <path d="M12 16h3" />
      <path d="M12 19h2.5" />
    </template>

    <template v-else-if="name === 'search'">
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-3.5-3.5" />
    </template>

    <template v-else-if="name === 'search_off'">
      <path d="m3 3 18 18" />
      <path d="M10.5 4.2A7 7 0 0 1 17.8 11.5" />
      <path d="M6.2 6.2a7 7 0 0 0 9.6 9.6" />
      <path d="m20 20-3.5-3.5" />
    </template>

    <template v-else-if="name === 'add'">
      <path d="M12 5v14" />
      <path d="M5 12h14" />
    </template>

    <template v-else-if="name === 'database'">
      <ellipse cx="12" cy="5" rx="7" ry="2.5" />
      <path d="M5 5v14c0 1.38 3.13 2.5 7 2.5s7-1.12 7-2.5V5" />
      <path d="M5 12c0 1.38 3.13 2.5 7 2.5s7-1.12 7-2.5" />
    </template>

    <template v-else-if="name === 'key'">
      <circle cx="7.5" cy="14.5" r="3.5" />
      <path d="M10.2 12.2 19 3.5" />
      <path d="M16 6.5 18.5 9" />
      <path d="M13.5 9 16 11.5" />
    </template>

    <template v-else-if="name === 'code_blocks'">
      <rect x="3" y="3" width="18" height="18" rx="3" />
      <path d="m10 9-3 3 3 3" />
      <path d="m14 9 3 3-3 3" />
    </template>

    <template v-else-if="name === 'description'">
      <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z" />
      <path d="M14 3v5h5" />
      <path d="M9 13h6" />
      <path d="M9 17h4" />
    </template>

    <template v-else-if="name === 'visibility'">
      <path d="M2 12s3.8-6 10-6 10 6 10 6-3.8 6-10 6-10-6-10-6Z" />
      <circle cx="12" cy="12" r="2.75" />
    </template>

    <template v-else-if="name === 'visibility_off'">
      <path d="M3 3l18 18" />
      <path d="M10.6 10.6a2.75 2.75 0 0 0 3.8 3.8" />
      <path d="M9.9 4.2A10.6 10.6 0 0 1 12 4c6.2 0 10 8 10 8a17.6 17.6 0 0 1-3.1 4.2" />
      <path d="M6.4 6.4A17.7 17.7 0 0 0 2 12s3.8 6 10 6a10.4 10.4 0 0 0 4-.8" />
    </template>

    <template v-else-if="name === 'error'">
      <circle cx="12" cy="12" r="9" />
      <path d="M12 8v5" />
      <path d="M12 16h.01" />
    </template>

    <template v-else-if="name === 'check_circle'">
      <circle cx="12" cy="12" r="9" />
      <path d="m8.5 12.5 2.5 2.5 4.5-5" />
    </template>

    <template v-else-if="name === 'arrow_back'">
      <path d="M19 12H5" />
      <path d="m11 6-6 6 6 6" />
    </template>

    <template v-else-if="name === 'delete'">
      <path d="M4 7h16" />
      <path d="M10 11v6" />
      <path d="M14 11v6" />
      <path d="M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12" />
      <path d="M9 7V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v3" />
    </template>

    <template v-else-if="name === 'tune'">
      <path d="M4 7h10" />
      <path d="M18 7h2" />
      <circle cx="16" cy="7" r="2" />
      <path d="M4 17h4" />
      <path d="M12 17h8" />
      <circle cx="10" cy="17" r="2" />
    </template>

    <template v-else-if="name === 'shield_lock'">
      <path d="M12 3 5 6v6c0 4.5 3 7.8 7 9 4-1.2 7-4.5 7-9V6l-7-3Z" />
      <circle cx="12" cy="11" r="1.5" />
      <path d="M12 12.5V15" />
    </template>

    <template v-else-if="name === 'chevron_right'">
      <path d="m9 6 6 6-6 6" />
    </template>

    <template v-else-if="name === 'folder_open'">
      <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v1" />
      <path d="M3 10h16l-1.5 8a2 2 0 0 1-2 1.5H5a2 2 0 0 1-2-2V10Z" />
    </template>

    <template v-else-if="name === 'cloud_download'">
      <path d="M12 12v8" />
      <path d="m9 17 3 3 3-3" />
      <path d="M17.5 16a4 4 0 0 0 .5-7.9A5.5 5.5 0 0 0 7.2 7.2 4 4 0 0 0 6.5 15.1" />
    </template>

    <template v-else-if="name === 'download'">
      <path d="M12 4v11" />
      <path d="m7 11 5 5 5-5" />
      <path d="M5 20h14" />
    </template>

    <template v-else-if="name === 'restore_page'">
      <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z" />
      <path d="M14 3v5h5" />
      <path d="M9 14a3 3 0 1 0 1-2.2" />
      <path d="M9 10v3h3" />
    </template>

    <template v-else-if="name === 'upload_file'">
      <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z" />
      <path d="M14 3v5h5" />
      <path d="M12 17v-6" />
      <path d="m9.5 13.5 2.5-2.5 2.5 2.5" />
    </template>

    <template v-else-if="name === 'warning'">
      <path d="M12 3 2.5 19.5a1 1 0 0 0 .87 1.5h17.26a1 1 0 0 0 .87-1.5L12 3Z" />
      <path d="M12 9v5" />
      <path d="M12 17h.01" />
    </template>

    <template v-else-if="name === 'info'">
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v5" />
      <path d="M12 8h.01" />
    </template>

    <template v-else-if="name === 'content_copy'">
      <rect x="9" y="9" width="11" height="11" rx="2" />
      <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
    </template>

    <template v-else-if="name === 'settings'">
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
    </template>

    <template v-else-if="name === 'checklist'">
      <path d="m3 7 2 2 4-4" />
      <path d="m3 17 2 2 4-4" />
      <path d="M13 7h8" />
      <path d="M13 17h8" />
    </template>

    <template v-else-if="name === 'check'">
      <path d="m5 12 5 5L20 7" />
    </template>

    <template v-else-if="name === 'terminal'">
      <rect x="3" y="4" width="18" height="16" rx="2.5" />
      <path d="m7 10 3 2.5L7 15" />
      <path d="M12.5 15H17" />
    </template>

    <template v-else-if="name === 'vpn_lock'">
      <circle cx="12" cy="12" r="9" />
      <path d="M3.6 9h16.8" />
      <path d="M3.6 15h16.8" />
      <path d="M12 3a13 13 0 0 0 0 18" />
      <path d="M12 3a13 13 0 0 1 0 18" />
    </template>

    <template v-else-if="name === 'bolt'">
      <path d="M13 2 4.5 13H11l-1 9 8.5-11H12l1-9Z" />
    </template>

    <template v-else-if="name === 'api_key'">
      <path d="M7 8 3 12l4 4" />
      <path d="m17 8 4 4-4 4" />
      <path d="m14 5-4 14" />
    </template>

    <template v-else-if="name === 'account'">
      <circle cx="12" cy="8" r="3.5" />
      <path d="M5 19a7 7 0 0 1 14 0" />
    </template>

    <template v-else-if="name === 'certificate'">
      <path d="M12 3 5 6v6c0 4.5 3 7.8 7 9 4-1.2 7-4.5 7-9V6l-7-3Z" />
      <path d="m9.2 12.2 2 2 3.8-4" />
    </template>

    <template v-else-if="name === 'globe'">
      <circle cx="12" cy="12" r="9" />
      <path d="M3.5 12h17" />
      <path d="M12 3a12 12 0 0 1 0 18" />
      <path d="M12 3a12 12 0 0 0 0 18" />
    </template>

    <template v-else-if="name === 'mail'">
      <rect x="3" y="5" width="18" height="14" rx="2" />
      <path d="m4 7 8 6 8-6" />
    </template>
  </svg>
</template>
