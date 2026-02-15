const base = "https://raw.communitydragon.org/latest/plugins/rcp-fe-lol-static-assets/global/default/images/ranked-emblem";

const iconByTier: Record<string, string> = {
  IRON: `${base}/emblem-iron.png`,
  BRONZE: `${base}/emblem-bronze.png`,
  SILVER: `${base}/emblem-silver.png`,
  GOLD: `${base}/emblem-gold.png`,
  PLATINUM: `${base}/emblem-platinum.png`,
  EMERALD: `${base}/emblem-emerald.png`,
  DIAMOND: `${base}/emblem-diamond.png`,
  MASTER: `${base}/emblem-master.png`,
  GRANDMASTER: `${base}/emblem-grandmaster.png`,
  CHALLENGER: `${base}/emblem-challenger.png`,
  UNRANKED: "/rank-unranked.svg",
};

export function rankIconUrl(rankIconKey: string): string {
  return iconByTier[rankIconKey?.toUpperCase()] ?? iconByTier.UNRANKED;
}

export function rankLabel(tier: string, division: string | null, lp: number | null): string {
  if (!tier || tier === "UNRANKED") {
    return "Unranked";
  }

  const divisionPart = division ? ` ${division}` : "";
  const lpPart = lp !== null && lp !== undefined ? ` - ${lp} LP` : "";
  return `${tier}${divisionPart}${lpPart}`;
}
