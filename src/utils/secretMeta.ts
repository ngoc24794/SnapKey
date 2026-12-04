import type { SecretSummary, SecretType } from '../types';
import type { IconName } from '../components/AppIcon.vue';

export interface SecretTypeMeta {
  icon: IconName;
  badgeClass: string;
  shortLabel: string;
}

const SECRET_TYPE_META: Record<SecretType, SecretTypeMeta> = {
  connection_string: {
    icon: 'database',
    badgeClass: 'bg-type-conn/15 text-type-conn',
    shortLabel: 'DB',
  },
  password: {
    icon: 'key',
    badgeClass: 'bg-type-password/15 text-type-password',
    shortLabel: 'PW',
  },
  env: {
    icon: 'code_blocks',
    badgeClass: 'bg-type-env/15 text-type-env',
    shortLabel: 'ENV',
  },
  note: {
    icon: 'description',
    badgeClass: 'bg-type-note/15 text-type-note',
    shortLabel: 'TXT',
  },
};

function normalizeLookup(input: string): string {
  return input
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[đĐ]/g, 'd')
    .toLowerCase();
}

function hasAnyKeyword(haystack: string, keywords: string[]): boolean {
  return keywords.some((kw) => haystack.includes(kw));
}

export function getSecretTypeMeta(type: SecretType): SecretTypeMeta {
  return SECRET_TYPE_META[type];
}

export function getSecretVisualMeta(
  secret: Pick<SecretSummary, 'secretType' | 'fieldCount' | 'title' | 'tags'>,
): SecretTypeMeta {
  const text = normalizeLookup(`${secret.title} ${secret.tags.join(' ')}`);

  if (hasAnyKeyword(text, ['redis', 'memcached', 'cache'])) {
    return {
      icon: 'bolt',
      badgeClass: 'bg-rose-500/15 text-rose-400',
      shortLabel: 'CACHE',
    };
  }

  if (
    secret.secretType === 'connection_string' ||
    hasAnyKeyword(text, [
      'postgres',
      'postgresql',
      'mysql',
      'mariadb',
      'mssql',
      'sql server',
      'sqlserver',
      'mongo',
      'oracle',
      'sqlite',
      'database',
      ' db',
      'db ',
      'db-',
      '-db',
    ]) ||
    secret.tags.some((t) => ['db', 'pg', 'sql'].includes(normalizeLookup(t)))
  ) {
    return SECRET_TYPE_META.connection_string;
  }

  if (hasAnyKeyword(text, ['vpn', 'fortigate', 'wireguard', 'openvpn', 'proxy', 'wifi', 'network'])) {
    return {
      icon: 'vpn_lock',
      badgeClass: 'bg-cyan-500/15 text-cyan-400',
      shortLabel: 'VPN',
    };
  }

  if (
    hasAnyKeyword(text, [
      'ssh',
      'server',
      'srv',
      'vps',
      'linux',
      'ubuntu',
      'bastion',
      'k8s',
      'kubernetes',
      'docker',
      'root',
    ])
  ) {
    return {
      icon: 'terminal',
      badgeClass: 'bg-emerald-500/15 text-emerald-400',
      shortLabel: 'SSH',
    };
  }

  if (hasAnyKeyword(text, ['cert', 'ssl', 'tls', 'pem', 'publickey', 'privatekey', 'rsa', 'gpg', 'license'])) {
    return {
      icon: 'certificate',
      badgeClass: 'bg-amber-500/15 text-amber-300',
      shortLabel: 'CERT',
    };
  }

  if (
    hasAnyKeyword(text, [
      'api',
      'openai',
      'token',
      'jwt',
      'oauth',
      'aws',
      'gcp',
      'azure',
      's3',
      'github',
      'gitlab',
      'webhook',
      'stripe',
    ])
  ) {
    return {
      icon: 'api_key',
      badgeClass: 'bg-blue-500/15 text-blue-400',
      shortLabel: 'API',
    };
  }

  if (secret.secretType === 'env' || hasAnyKeyword(text, ['.env', ' env', 'env '])) {
    return SECRET_TYPE_META.env;
  }

  if (
    hasAnyKeyword(text, ['smtp', 'mail', 'email', 'gmail', 'outlook'])
  ) {
    return {
      icon: 'mail',
      badgeClass: 'bg-indigo-500/15 text-indigo-400',
      shortLabel: 'MAIL',
    };
  }

  if (
    secret.fieldCount >= 2 ||
    hasAnyKeyword(text, ['account', 'login', 'tai khoan', 'portal', 'admin', 'user'])
  ) {
    return {
      icon: 'account',
      badgeClass: 'bg-teal-500/15 text-teal-400',
      shortLabel: 'ACC',
    };
  }

  return SECRET_TYPE_META[secret.secretType];
}

export function getFieldIcon(key: string): IconName {
  const k = normalizeLookup(key);
  if (hasAnyKeyword(k, ['pass', 'pwd', 'mat khau', 'secret', 'pin', 'otp'])) {
    return 'key';
  }
  if (hasAnyKeyword(k, ['user', 'tai khoan', 'login', 'account', 'admin', 'name'])) {
    return 'account';
  }
  if (hasAnyKeyword(k, ['mail', 'email'])) {
    return 'mail';
  }
  if (hasAnyKeyword(k, ['url', 'link', 'endpoint', 'domain', 'web', 'portal'])) {
    return 'globe';
  }
  if (hasAnyKeyword(k, ['host', 'ip', 'server', 'ssh', 'port'])) {
    return 'terminal';
  }
  if (hasAnyKeyword(k, ['db', 'database', 'schema', 'conn'])) {
    return 'database';
  }
  if (hasAnyKeyword(k, ['token', 'key', 'api', 'client', 'org'])) {
    return 'api_key';
  }
  return 'description';
}

export function formatRelativeTimeVi(isoDate: string | null): string {
  if (!isoDate) {
    return 'Chưa có';
  }
  const timestamp = Date.parse(isoDate);
  if (Number.isNaN(timestamp)) {
    return isoDate;
  }
  const diffMs = Date.now() - timestamp;
  const diffMins = Math.floor(diffMs / 60000);
  if (diffMins < 1) {
    return 'Vừa xong';
  }
  if (diffMins < 60) {
    return `${diffMins} phút trước`;
  }
  const diffHours = Math.floor(diffMins / 60);
  if (diffHours < 24) {
    return `${diffHours} giờ trước`;
  }
  const diffDays = Math.floor(diffHours / 24);
  if (diffDays < 30) {
    return `${diffDays} ngày trước`;
  }
  return new Date(timestamp).toLocaleDateString('vi-VN');
}

export function formatFileSizeKb(bytes: number): string {
  const kb = Math.max(1, Math.round(bytes / 1024));
  return `${kb} KB`;
}
