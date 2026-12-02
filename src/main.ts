import { featureModules, type FeatureModule, type ModuleId } from "./features/catalog";

const appElement = document.querySelector<HTMLElement>("#app");

if (!appElement) {
  throw new Error("KarasuFlow root element was not found.");
}

const app: HTMLElement = appElement;

let selectedModule: ModuleId | null = null;

function element<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className?: string,
  text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  return node;
}

function statusPill(text: string, kind: "progress" | "planned"): HTMLSpanElement {
  const pill = element("span", `status-pill status-pill--${kind}`, text);
  return pill;
}

function createModuleCard(module: FeatureModule): HTMLElement {
  const card = element("article", "module-card");
  const top = element("div", "module-card__top");
  top.append(element("span", "module-card__mark", module.name.slice(0, 1)));
  top.append(statusPill("Planned", "planned"));

  const title = element("h3", undefined, module.name);
  const summary = element("p", "module-card__summary", module.summary);
  const backlog = element("p", "module-card__backlog", `Backlog: ${module.backlog}`);
  const button = element("button", "text-button", "Explore this area");
  button.type = "button";
  button.dataset.module = module.id;
  button.setAttribute("aria-label", `Explore the ${module.name} contribution area`);

  card.append(top, title, summary, backlog, button);
  return card;
}

function createShell(): HTMLElement {
  const shell = element("div", "shell");
  const sidebar = element("aside", "sidebar");
  sidebar.setAttribute("aria-label", "Main navigation");

  const brand = element("div", "brand");
  brand.append(element("span", "brand__symbol", "K"));
  const brandText = element("div", "brand__text");
  brandText.append(
    element("strong", undefined, "KarasuFlow"),
    element("span", undefined, "Desktop companion"),
  );
  brand.append(brandText);

  const navigation = element("nav", "navigation");
  const overviewButton = element("button", "navigation__button", "Overview");
  overviewButton.type = "button";
  overviewButton.dataset.route = "overview";
  overviewButton.setAttribute("aria-current", "page");
  navigation.append(overviewButton);
  const sidebarNote = element("div", "sidebar-note");
  sidebarNote.append(
    element("span", "eyebrow", "PROJECT STATUS"),
    element("p", undefined, "Pre-alpha · Windows first · Offline core"),
  );

  sidebar.append(brand, navigation, sidebarNote);
  const main = element("main", "main-content");
  main.id = "main-content";
  main.setAttribute("aria-live", "polite");
  shell.append(sidebar, main);
  return shell;
}

function renderOverview(main: HTMLElement): void {
  const page = element("div", "page");
  const header = element("header", "page-header");
  const intro = element("div");
  intro.append(
    element("p", "eyebrow", "YOUR DESKTOP. YOUR RULES."),
    element("h1", undefined, "A calmer desktop, shaped by the community."),
    element(
      "p",
      "page-header__description",
      "KarasuFlow is being built in small, independent pieces. This first shell is a map of the work ahead.",
    ),
  );
  header.append(intro, statusPill("Foundation in progress", "progress"));

  const notice = element("section", "notice");
  notice.setAttribute("aria-label", "Current implementation status");
  notice.append(
    element("span", "notice__icon", "i"),
    element(
      "p",
      undefined,
      "This is an early project shell. It does not control windows, run routines, show a pet, or connect to an AI provider yet.",
    ),
  );

  const sectionHeading = element("div", "section-heading");
  const sectionHeadingCopy = element("div");
  sectionHeadingCopy.append(
    element("h2", undefined, "Build a piece"),
    element("p", undefined, "Each area has its own scope and open questions."),
  );
  sectionHeading.append(sectionHeadingCopy);
  const grid = element("div", "module-grid");
  for (const module of featureModules) grid.append(createModuleCard(module));

  const contribution = element("section", "contribution-callout");
  const contributionCopy = element("div");
  contributionCopy.append(
    element("p", "eyebrow", "OPEN SOURCE BY DESIGN"),
    element("h2", undefined, "Good first contributions are small and reviewable."),
    element(
      "p",
      undefined,
      "Pick a scoped backlog item, discuss major changes first, and leave the next contributor a clear seam to build on.",
    ),
  );
  contribution.append(contributionCopy, element("span", "contribution-callout__count", "21\nbacklog tasks"));

  page.append(header, notice, sectionHeading, grid, contribution);
  main.replaceChildren(page);
}

function renderModule(module: FeatureModule, main: HTMLElement): void {
  const page = element("div", "page page--detail");
  const backButton = element("button", "back-button", "← Back to overview");
  backButton.type = "button";
  backButton.dataset.route = "overview";

  const heading = element("header", "detail-header");
  heading.append(
    element("p", "eyebrow", `CONTRIBUTION AREA · ${module.backlog}`),
    element("h1", undefined, module.name),
    element("p", "page-header__description", module.summary),
    statusPill("Not implemented", "planned"),
  );

  const note = element("section", "notice");
  note.append(
    element("span", "notice__icon", "i"),
    element(
      "p",
      undefined,
      "This page describes a place to contribute. No feature behavior is available here yet; use the backlog and SDD to agree on a small scope before coding.",
    ),
  );

  const ideas = element("section", "detail-section");
  ideas.append(
    element("h2", undefined, "Open contribution seams"),
    element("p", "detail-section__intro", "These are starting points, not a closed specification."),
  );
  const list = element("ul", "contribution-list");
  for (const area of module.contributionAreas) {
    const item = element("li");
    item.append(element("span", "contribution-list__bullet", "↗"), element("span", undefined, area));
    list.append(item);
  }
  ideas.append(list);

  page.append(backButton, heading, note, ideas);
  main.replaceChildren(page);
}

function render(): void {
  const shell = createShell();
  const main = shell.querySelector<HTMLElement>("#main-content");
  if (!main) return;

  const module = featureModules.find((candidate) => candidate.id === selectedModule);
  if (module) {
    renderModule(module, main);
  } else {
    renderOverview(main);
  }

  app.replaceChildren(shell);
}

app.addEventListener("click", (event: MouseEvent) => {
  const target = event.target;
  if (!(target instanceof Element)) return;

  const moduleButton = target.closest<HTMLButtonElement>("[data-module]");
  if (moduleButton?.dataset.module) {
    const selected = featureModules.find((module) => module.id === moduleButton.dataset.module);
    if (selected) {
      selectedModule = selected.id;
      render();
    }
    return;
  }

  const routeButton = target.closest<HTMLButtonElement>("[data-route]");
  if (routeButton?.dataset.route) {
    selectedModule = null;
    render();
  }
});

render();
