// What every page but the app itself runs: the theme button in its top bar.
import { themeButton } from "./theme";
import { currentLocale, installLocale, languageButton, loadUkrainian, registerLazyTranslations, translateText, withUkrainian, writtenIn } from "./i18n";
import { countVisit } from "./count";
import { openFeedback } from "./feedback";
import { showWays } from "./support";
import { mountPolicyBuilder } from "./policy-builder";

const written = writtenIn();
installLocale();
// The articles' Ukrainian, only to read a page in the other language: an
// English reader of an English page, or a Ukrainian one of a /uk/ page, never loads it.
let guideCopy = false;
const needGuideCopy = () => {
  if (guideCopy || currentLocale() === written) return;
  guideCopy = true;
  withUkrainian(() => import("./guide-i18n").then((m) => registerLazyTranslations(m.GUIDE_UK)));
  void loadUkrainian().catch(() => undefined);
};
needGuideCopy();
window.addEventListener("hexscope:locale", needGuideCopy);
// An article is written in each language at build: the button opens the other page.
const toOther = (locale: string) => {
  const path = location.pathname;
  location.href = (locale === "uk" ? `/uk${path}` : path.replace(/^\/uk(\/|$)/, "/")) + location.hash;
};
const ownPages = document.documentElement.dataset.page === "article";
document.querySelector(".topbar .actions")?.prepend(languageButton(ownPages ? toOther : undefined), themeButton());
countVisit();

const ways = document.getElementById("support-ways");
if (ways) showWays(ways);
const builder = document.getElementById("policy-builder");
if (builder) mountPolicyBuilder(builder);
for (const b of document.querySelectorAll<HTMLButtonElement>("[data-feedback]")) b.addEventListener("click", () => openFeedback({ kind: "idea" }));
for (const b of document.querySelectorAll<HTMLButtonElement>("[data-feedback-teams]")) {
  b.addEventListener("click", () => {
    const topic = b.dataset.feedbackTeams?.trim() || "Teams & Compliance inquiry";
    openFeedback({
      kind: "idea",
      prefill: `${topic}\n\nTeam / company:\nWhat we need:\n`,
    });
  });
}

// At the end of every article: a way to tell the developer, and to thank them.
const article = document.querySelector<HTMLElement>(".story-text");
const isTeamsPage = /(?:^|\/)teams(?:\.html)?$/.test(location.pathname);
if (article && !ways) {
  const foot = document.createElement("p");
  foot.className = "story-foot story-reach";
  const write = document.createElement("button");
  write.className = "link";
  write.textContent = "Something wrong or missing? Write to the developer";
  write.addEventListener("click", () => openFeedback({ kind: "idea" }));
  const support = document.createElement("a");
  // Beside the article: /support, or /uk/support from a Ukrainian page.
  support.href = "support";
  support.textContent = "Support the project";
  if (isTeamsPage) {
    foot.append(write, document.createTextNode(" · "), support);
  } else {
    const teams = document.createElement("a");
    teams.href = "teams";
    teams.textContent = "For teams";
    foot.append(write, document.createTextNode(" · "), teams, document.createTextNode(" · "), support);
  }
  article.append(foot);
}

// Keep the article's language in step with the shared language selector so
// assistive technology reads every guide in the language currently displayed.
const guide = document.querySelector<HTMLElement>(".story-text");
if (guide) {
  if (window.matchMedia("(max-width: 560px)").matches) {
    document.querySelectorAll<HTMLDetailsElement>(".guide-more-topic > details").forEach((topic) => (topic.open = false));
  }

  const syncLanguage = () => {
    const locale = currentLocale();
    document.documentElement.lang = locale;
    guide.lang = locale;
  };
  syncLanguage();
  window.addEventListener("hexscope:locale", syncLanguage);

  const layout = guide.closest<HTMLElement>(".guide-layout");
  const headings = Array.from(guide.querySelectorAll<HTMLElement>(":scope > section > h2"));
  if (layout && headings.length) {
    const mobileToc = document.createElement("details");
    mobileToc.className = "guide-toc-mobile";
    const mobileSummary = document.createElement("summary");
    const mobileNav = document.createElement("nav");
    const mobileList = document.createElement("ol");
    mobileNav.append(mobileList);
    mobileToc.append(mobileSummary, mobileNav);

    const toc = document.createElement("nav");
    toc.className = "guide-toc";
    const title = document.createElement("h2");
    title.id = "guide-toc-title";
    toc.setAttribute("aria-labelledby", title.id);
    mobileNav.setAttribute("aria-label", "On this page");

    const list = document.createElement("ol");
    const links: HTMLAnchorElement[] = [];
    const mobileLinks: HTMLAnchorElement[] = [];
    headings.forEach((heading, index) => {
      heading.id = `guide-section-${index + 1}`;
      heading.tabIndex = -1;
      const link = document.createElement("a");
      link.href = `#${heading.id}`;
      const mobileLink = document.createElement("a");
      mobileLink.href = link.href;
      const item = document.createElement("li");
      item.append(link);
      list.append(item);
      const mobileItem = document.createElement("li");
      mobileItem.append(mobileLink);
      mobileList.append(mobileItem);
      links.push(link);
      mobileLinks.push(mobileLink);
    });

    const syncContents = () => {
      const contentsTitle = translateText("On this page", currentLocale());
      title.textContent = contentsTitle;
      mobileSummary.textContent = contentsTitle;
      mobileNav.setAttribute("aria-label", contentsTitle);
      headings.forEach((heading, index) => {
        const label = heading.cloneNode(true) as HTMLElement;
        label.querySelector(".num")?.remove();
        const contents = label.textContent?.replace(/\s+/g, " ").trim() ?? "";
        links[index].textContent = contents;
        mobileLinks[index].textContent = contents;
      });
    };

    toc.append(title, list);
    layout.append(toc, mobileToc);
    syncContents();
    window.addEventListener("hexscope:locale", syncContents);

    const setCurrentSection = (current: number) => {
      for (const group of [links, mobileLinks]) {
        group.forEach((link, index) => {
          if (index === current) link.setAttribute("aria-current", "location");
          else link.removeAttribute("aria-current");
        });
      }
    };
    links.forEach((link, index) => {
      // Keep the current marker responsive even when a short last section
      // cannot scroll its heading past the normal reading-line threshold.
      link.addEventListener("click", () => setCurrentSection(index));
    });
    mobileLinks.forEach((link, index) => link.addEventListener("click", () => {
      setCurrentSection(index);
      mobileToc.open = false;
    }));

    let scrollFrame = 0;
    const syncCurrentSection = () => {
      if (scrollFrame) return;
      scrollFrame = window.requestAnimationFrame(() => {
        scrollFrame = 0;
        const root = document.documentElement;
        const pageHeight = Math.max(root.scrollHeight, document.body.scrollHeight);
        const canScroll = pageHeight > window.innerHeight + 1;
        const atBottom = canScroll && window.scrollY + window.innerHeight >= pageHeight - 2;
        let current = atBottom ? headings.length - 1 : 0;
        if (!atBottom) {
          headings.forEach((heading, index) => {
            if (heading.getBoundingClientRect().top <= 112) current = index;
          });
        }
        setCurrentSection(current);
      });
    };
    window.addEventListener("scroll", syncCurrentSection, { passive: true });
    window.addEventListener("resize", syncCurrentSection);
    window.addEventListener("hashchange", syncCurrentSection);
    syncCurrentSection();
  }
}
