import { redirect } from "next/navigation";
import { routing } from "@/i18n/routing";

// Redirect root path to default locale
export default function RootPage() {
  const redirectPath = `/${routing.defaultLocale}`;
  redirect(redirectPath);
}
