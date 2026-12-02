export type ModuleId =
  | "pet"
  | "desk"
  | "actions"
  | "ai"
  | "plugins"
  | "studio";

export interface FeatureModule {
  id: ModuleId;
  name: string;
  summary: string;
  backlog: string;
  contributionAreas: string[];
}

/**
 * The catalog is deliberately descriptive: entries are contribution areas,
 * not promises that the feature already works.
 */
export const featureModules: FeatureModule[] = [
  {
    id: "pet",
    name: "KarasuPet",
    summary: "Optional desktop companions and locally licensed animation packs.",
    backlog: "B03–B04, B10",
    contributionAreas: [
      "Define a small, versioned pet manifest.",
      "Add bounded idle and movement animation states.",
      "Create or contribute artwork with clear licensing and attribution.",
    ],
  },
  {
    id: "desk",
    name: "KarasuDesk",
    summary: "Workspace profiles for saving and restoring selected windows.",
    backlog: "B05–B07, B11",
    contributionAreas: [
      "Build a platform adapter that respects operating-system access limits.",
      "Handle display changes and keep restored windows visible.",
      "Design versioned local storage and recovery behavior.",
    ],
  },
  {
    id: "actions",
    name: "KarasuActions",
    summary: "Small, local routines that the user can preview and stop.",
    backlog: "B12–B14",
    contributionAreas: [
      "Specify typed actions with an allowlist and dry-run behavior.",
      "Add cancellation and clear failure reporting.",
      "Keep timers and reminders local and easy to disable.",
    ],
  },
  {
    id: "ai",
    name: "KarasuAI",
    summary: "Optional adapters for providers chosen and paid for by the user.",
    backlog: "B15–B18",
    contributionAreas: [
      "Design explicit consent, cost notices and credential handling.",
      "Bound and redact any structured desktop context.",
      "Compare structured context with screenshots on the same tasks.",
    ],
  },
  {
    id: "plugins",
    name: "KarasuPlugins",
    summary: "A future extension contract with declared capabilities.",
    backlog: "B19",
    contributionAreas: [
      "Propose a versioned manifest and compatibility rules.",
      "Document a threat model before designing executable extensions.",
      "Keep unrecognized capabilities denied by default.",
    ],
  },
  {
    id: "studio",
    name: "KarasuStudio",
    summary: "A future editor for creating and validating pet packs.",
    backlog: "B20",
    contributionAreas: [
      "Explore a non-code authoring flow for declarative packs.",
      "Reuse the same manifest validation as the desktop app.",
      "Include export checks for asset paths and licensing metadata.",
    ],
  },
];
