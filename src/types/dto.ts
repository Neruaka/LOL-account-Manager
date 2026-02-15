export type RankTier =
  | "IRON"
  | "BRONZE"
  | "SILVER"
  | "GOLD"
  | "PLATINUM"
  | "EMERALD"
  | "DIAMOND"
  | "MASTER"
  | "GRANDMASTER"
  | "CHALLENGER"
  | "UNRANKED";

export interface ApiErrorDto {
  code: string;
  message: string;
  retry_after_seconds?: number;
}

export interface SettingsDto {
  riot_api_key: string;
  platform_region: string;
  regional_region: string;
  ui_theme: string;
  ui_language: string;
  live_poll_seconds: number;
  auto_open_companion: boolean;
  updated_at: string;
}

export interface SettingsUpdateDto {
  riot_api_key?: string;
  live_poll_seconds?: number;
  auto_open_companion?: boolean;
  ui_theme?: string;
  ui_language?: string;
}

export interface KeyValidationDto {
  valid: boolean;
  status: "valid" | "invalid" | "rate_limited";
  message: string;
  retry_after_seconds?: number;
}

export interface AccountCardDto {
  id: string;
  display_name: string | null;
  riot_id: string;
  rank_tier: RankTier;
  rank_division: string | null;
  rank_lp: number | null;
  rank_icon_key: string;
  is_in_game: boolean;
  last_rank_sync_at: string | null;
}

export interface AccountDetailDto {
  id: string;
  display_name: string | null;
  login_username: string;
  login_password: string;
  riot_game_name: string;
  riot_tag_line: string;
  puuid: string | null;
  summoner_id: string | null;
  rank_tier: RankTier;
  rank_division: string | null;
  rank_lp: number | null;
  rank_icon_key: string;
  is_live_enabled: boolean;
  is_in_game: boolean;
  last_rank_sync_at: string | null;
  last_history_sync_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface AccountCreateDto {
  display_name?: string | null;
  login_username: string;
  login_password: string;
  riot_game_name: string;
  riot_tag_line: string;
}

export interface AccountUpdateDto {
  display_name?: string | null;
  login_username: string;
  login_password: string;
  riot_game_name: string;
  riot_tag_line: string;
  is_live_enabled: boolean;
}

export interface MatchDto {
  match_id: string;
  queue_id: number;
  queue_label: string;
  champion_name: string;
  kills: number;
  deaths: number;
  assists: number;
  win: boolean;
  game_end_at: string;
  duration_seconds: number;
  kda: string;
}

export interface SyncResultDto {
  account_id: string;
  synced_rank: boolean;
  synced_matches: number;
  status: string;
  message: string;
  synced_at: string;
}

export interface LiveOpponentDto {
  puuid: string;
  riot_id: string;
  champion: string;
  rank_tier: RankTier;
  rank_division: string | null;
  rank_lp: number | null;
  rank_icon_key: string;
}

export interface LiveAccountDto {
  account_id: string;
  riot_id: string;
  champion: string;
  queue_label: string;
  started_at: string;
  opponents: LiveOpponentDto[];
}

export interface LiveSnapshotDto {
  updated_at: string;
  accounts_in_game: LiveAccountDto[];
}
