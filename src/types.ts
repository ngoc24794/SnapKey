export type SecretType = 'password' | 'connection_string' | 'env' | 'note';

export interface VaultStatus {
  initialized: boolean;
  unlocked: boolean;
  isDev: boolean;
}

export interface SecretSummary {
  id: string;
  title: string;
  tags: string[];
  secretType: SecretType;
  updatedAt: string;
}

export interface SecretDetail extends SecretSummary {
  secret: string;
}

export interface CreateSecretInput {
  title: string;
  tags: string[];
  secretType: SecretType;
  secret: string;
}

export interface UpdateSecretInput {
  id: string;
  title: string;
  tags: string[];
  secretType: SecretType;
  secret: string;
}
