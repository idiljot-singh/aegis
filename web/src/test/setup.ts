import "@testing-library/jest-dom/vitest";
import { configure } from "@testing-library/react";

// findBy*/waitFor default to 1 s, too short when the machine is busy (WP 2.4 flake).
configure({ asyncUtilTimeout: 5_000 });
