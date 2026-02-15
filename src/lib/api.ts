import { invoke } from "@tauri-apps/api/core";
import type {
  AccountCardDto,
  AccountCreateDto,
  AccountDetailDto,
  AccountUpdateDto,
  ApiErrorDto,
  KeyValidationDto,
  LiveSnapshotDto,
  MatchDto,
  SettingsDto,
  SettingsUpdateDto,
  SyncResultDto,
} from "../types/dto";

export class AppError extends Error {
  code: string;
  retryAfterSeconds?: number;

  constructor(payload: ApiErrorDto) {
    super(payload.message);
    this.name = "AppError";
    this.code = payload.code;
    this.retryAfterSeconds = payload.retry_after_seconds;
  }
}

function toAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null) {
    const maybe = error as Record<string, unknown>;
    if (typeof maybe.code === "string" && typeof maybe.message === "string") {
      return new AppError({
        code: maybe.code,
        message: maybe.message,
        retry_after_seconds:
          typeof maybe.retry_after_seconds === "number"
            ? maybe.retry_after_seconds
            : undefined,
      });
    }
  }

  return new AppError({
    code: "UNKNOWN_ERROR",
    message: error instanceof Error ? error.message : "Unknown app error",
  });
}

async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (error) {
    throw toAppError(error);
  }
}

export function settingsGet(): Promise<SettingsDto> {
  return safeInvoke<SettingsDto>("settings_get");
}

export function settingsUpsert(input: SettingsUpdateDto): Promise<SettingsDto> {
  return safeInvoke<SettingsDto>("settings_upsert", { input });
}

export function settingsValidateRiotKey(apiKey?: string): Promise<KeyValidationDto> {
  if (apiKey !== undefined) {
    return safeInvoke<KeyValidationDto>("settings_validate_riot_key", { apiKey });
  }

  return safeInvoke<KeyValidationDto>("settings_validate_riot_key");
}

export function accountsList(): Promise<AccountCardDto[]> {
  return safeInvoke<AccountCardDto[]>("accounts_list");
}

export function accountsGet(accountId: string): Promise<AccountDetailDto> {
  return safeInvoke<AccountDetailDto>("accounts_get", { accountId });
}

export function accountsCreate(input: AccountCreateDto): Promise<AccountDetailDto> {
  return safeInvoke<AccountDetailDto>("accounts_create", { input });
}

export function accountsUpdate(accountId: string, input: AccountUpdateDto): Promise<AccountDetailDto> {
  return safeInvoke<AccountDetailDto>("accounts_update", { accountId, input });
}

export function accountsDelete(accountId: string): Promise<void> {
  return safeInvoke<void>("accounts_delete", { accountId });
}

export function accountsSync(accountId: string): Promise<SyncResultDto> {
  return safeInvoke<SyncResultDto>("accounts_sync", { accountId });
}

export function historyList(accountId: string, limit = 20): Promise<MatchDto[]> {
  return safeInvoke<MatchDto[]>("history_list", { accountId, limit });
}

export function liveSnapshot(): Promise<LiveSnapshotDto> {
  return safeInvoke<LiveSnapshotDto>("live_snapshot");
}

export function companionShow(): Promise<void> {
  return safeInvoke<void>("companion_show");
}

export function companionHide(): Promise<void> {
  return safeInvoke<void>("companion_hide");
}

export function devtoolsOpen(label?: "main" | "companion"): Promise<void> {
  return safeInvoke<void>("devtools_open", { label });
}
