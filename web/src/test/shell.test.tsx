import { render, screen, within } from "@testing-library/react";
import { createMemoryHistory } from "@tanstack/react-router";
import { RouterProvider } from "@tanstack/react-router";
import { makeRouter } from "@/router";
import { NAV } from "@/nav";

test("shell renders landmarks and every navigation entry", async () => {
  const router = makeRouter(createMemoryHistory({ initialEntries: ["/"] }));
  render(<RouterProvider router={router} />);

  const nav = await screen.findByRole("navigation", { name: "Main" });
  for (const { title } of NAV) {
    expect(within(nav).getByRole("link", { name: title })).toBeInTheDocument();
  }
  expect(screen.getByRole("banner")).toBeInTheDocument();
  expect(screen.getByRole("main")).toBeInTheDocument();
  expect(screen.getByRole("heading", { level: 1, name: "Dashboard" })).toBeInTheDocument();
});
