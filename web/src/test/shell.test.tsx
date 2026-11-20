import "@testing-library/jest-dom/vitest";
import { screen, within } from "@testing-library/react";
import { renderApp } from "@/test/helpers";
import { NAV } from "@/nav";

const EMPTY_REVIEW = { counts: { go: 0, conditional: 0, no_go: 0, not_assessed: 0 }, fixes: [], items: { items: [], next_cursor: null } };

test("shell shows landmarks and the entries the role may see", async () => {
  renderApp("/", { "GET /api/v1/review": EMPTY_REVIEW, "GET /api/v1/risk-acceptances": { items: [] }, "GET /api/v1/controls": { items: [] } });
  const nav = await screen.findByRole("navigation", { name: "Main" });
  for (const title of ["Dashboard", "Inventory", "Threat Profile", "Controls", "Risk exceptions", "Heatmap", "Trends", "Frameworks", "Reports"]) {
    expect(await within(nav).findByRole("link", { name: title })).toBeInTheDocument();
  }
  // the analyst has none of the settings permissions
  expect(within(nav).queryByRole("link", { name: "Settings" })).not.toBeInTheDocument();
  expect(screen.getByRole("banner")).toBeInTheDocument();
  expect(screen.getByRole("main")).toBeInTheDocument();
  expect(await screen.findByRole("heading", { level: 1, name: "Dashboard" })).toBeInTheDocument();
  expect(await screen.findByText("No assets yet")).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "Add your first agent" })).toBeInTheDocument();
});

test("phase 3 to 8 sections are not in the navigation", () => {
  const titles = NAV.map((n) => n.title);
  for (const gone of ["Intelligence", "Validation", "Training", "Assistant", "Integrations"]) expect(titles).not.toContain(gone);
});

test("signed out goes to the sign-in page with the error text", async () => {
  renderApp("/sign-in?error=no_access", {});
  expect(await screen.findByRole("heading", { name: "Sign in" })).toBeInTheDocument();
  expect(screen.getByRole("alert")).toHaveTextContent("no access");
  expect(screen.getByRole("link", { name: "Sign in" })).toHaveAttribute("href", "/api/v1/auth/login");
});
