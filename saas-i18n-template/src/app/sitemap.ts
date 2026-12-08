import { MetadataRoute } from "next";
import { routing } from "@/i18n/routing";

const baseUrl = process.env.NEXT_PUBLIC_APP_URL || "https://example.com";

export default function sitemap(): MetadataRoute.Sitemap {
  const locales = routing.locales;
  const paths = ["", "pricing", "login", "register", "dashboard"];

  return locales.flatMap((locale) =>
    paths.map((path) => ({
      url: `${baseUrl}/${locale}${path ? "/" + path : ""}`,
      lastModified: new Date(),
      changeFrequency: "weekly",
      priority: path === "" ? 1 : 0.8,
    }))
  );
}
