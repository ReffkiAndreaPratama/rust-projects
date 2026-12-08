import Link from "next/link";
import { useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";

export default function Pricing({
  params: { locale },
}: {
  params: { locale: string };
}) {
  return <div className="py-10">{/* halaman pricing standalone */}</div>;
}
