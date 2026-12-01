import type { Metadata } from "next";
import "./style.css";

const deploymentHost = process.env.VERCEL_PROJECT_PRODUCTION_URL;

export const metadata: Metadata = {
  metadataBase: new URL(deploymentHost ? `https://${deploymentHost}` : "https://anshsingh050404.github.io"),
  title: "Rex — Pick up where you left off",
  description: "A desktop workspace for OpenCode. Open a project, watch the work, and return to the same thread tomorrow.",
  openGraph: {
    type: "website",
    title: "Rex — Pick up where you left off",
    description: "A desktop workspace for OpenCode.",
    images: [`${process.env.NEXT_PUBLIC_BASE_PATH ?? ""}/rex-social.png`],
  },
  twitter: { card: "summary_large_image" },
};

export default function Layout({ children }: Readonly<{ children: React.ReactNode }>) {
  return <html lang="en"><body>{children}</body></html>;
}
