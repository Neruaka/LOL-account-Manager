import { rankIconUrl, rankLabel } from "../lib/rankIcons";

interface RankBadgeProps {
  rankIconKey: string;
  rankTier: string;
  rankDivision: string | null;
  rankLp: number | null;
  size?: "small" | "medium";
}

export function RankBadge({
  rankIconKey,
  rankTier,
  rankDivision,
  rankLp,
  size = "small",
}: RankBadgeProps) {
  return (
    <div className={`rank-badge ${size === "medium" ? "rank-badge-medium" : ""}`}>
      <img
        src={rankIconUrl(rankIconKey)}
        alt={`${rankTier} emblem`}
        className="rank-icon"
        loading="lazy"
      />
      <span>{rankLabel(rankTier, rankDivision, rankLp)}</span>
    </div>
  );
}
