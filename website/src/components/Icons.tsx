interface IconProps {
  size?: number;
  className?: string;
}

export function SearchIcon({ size = 16, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <circle cx="10.5" cy="10.5" r="6.5" />
      <line x1="15.5" y1="15.5" x2="21" y2="21" />
    </svg>
  );
}

export function SunIcon({ size = 16, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r="4.5" />
      <line x1="12" y1="2" x2="12" y2="5" />
      <line x1="12" y1="19" x2="12" y2="22" />
      <line x1="2" y1="12" x2="5" y2="12" />
      <line x1="19" y1="12" x2="22" y2="12" />
      <line x1="4.9" y1="4.9" x2="7.1" y2="7.1" />
      <line x1="16.9" y1="16.9" x2="19.1" y2="19.1" />
      <line x1="19.1" y1="4.9" x2="16.9" y2="7.1" />
      <line x1="7.1" y1="16.9" x2="4.9" y2="19.1" />
    </svg>
  );
}

export function MoonIcon({ size = 16, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z" />
    </svg>
  );
}

export function CopyIcon({ size = 14, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <rect x="9" y="9" width="11" height="11" />
      <polyline points="5 15 4 15 4 4 15 4 15 5" />
    </svg>
  );
}

export function CheckIcon({ size = 14, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.5"
      className={className}
      aria-hidden="true"
    >
      <polyline points="4 12.5 9.5 18 20 6.5" />
    </svg>
  );
}

export function MenuIcon({ size = 18, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <line x1="3" y1="6" x2="21" y2="6" />
      <line x1="3" y1="12" x2="21" y2="12" />
      <line x1="3" y1="18" x2="21" y2="18" />
    </svg>
  );
}

export function CloseIcon({ size = 18, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <line x1="5" y1="5" x2="19" y2="19" />
      <line x1="19" y1="5" x2="5" y2="19" />
    </svg>
  );
}

export function BackArrowIcon({ size = 16, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <polyline points="11 6 5 12 11 18" />
      <line x1="5" y1="12" x2="20" y2="12" />
    </svg>
  );
}

export function WindowsIcon({ size = 16, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="currentColor"
      className={className}
      aria-hidden="true"
    >
      <polygon points="3 5.5 10.5 4.4 10.5 11.4 3 11.4" />
      <polygon points="11.8 4.2 21 3 21 11.4 11.8 11.4" />
      <polygon points="3 12.6 10.5 12.6 10.5 19.6 3 18.5" />
      <polygon points="11.8 12.6 21 12.6 21 21 11.8 19.8" />
    </svg>
  );
}

export function ExternalIcon({ size = 14, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className={className}
      aria-hidden="true"
    >
      <polyline points="14 4 20 4 20 10" />
      <line x1="20" y1="4" x2="10" y2="14" />
      <polyline points="10 6 4 6 4 20 18 20 18 14" />
    </svg>
  );
}

export function TileGlyph({
  kind,
  size = 28,
}: {
  kind: "docs" | "components" | "themes" | "os" | "i18n" | "llms";
  size?: number;
}) {
  switch (kind) {
    case "docs":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden="true">
          <rect x="4" y="3" width="16" height="18" />
          <line x1="8" y1="8" x2="16" y2="8" />
          <line x1="8" y1="12" x2="16" y2="12" />
          <line x1="8" y1="16" x2="13" y2="16" />
        </svg>
      );
    case "components":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden="true">
          <rect x="3" y="3" width="8" height="8" />
          <rect x="13" y="3" width="8" height="8" />
          <rect x="3" y="13" width="8" height="8" />
          <rect x="13" y="13" width="8" height="8" fill="currentColor" />
        </svg>
      );
    case "themes":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden="true">
          <rect x="3" y="3" width="18" height="18" />
          <rect x="3" y="3" width="9" height="9" fill="currentColor" />
          <rect x="12" y="12" width="9" height="9" fill="currentColor" opacity="0.45" />
        </svg>
      );
    case "os":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden="true">
          <rect x="6" y="2" width="12" height="20" />
          <line x1="6" y1="18" x2="18" y2="18" />
          <line x1="11" y1="20" x2="13" y2="20" />
        </svg>
      );
    case "i18n":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden="true">
          <rect x="3" y="4" width="18" height="16" />
          <line x1="7" y1="9" x2="17" y2="9" />
          <line x1="12" y1="6" x2="12" y2="18" />
          <polyline points="8 15 12 11 16 15" />
        </svg>
      );
    case "llms":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden="true">
          <polyline points="7 8 3 12 7 16" />
          <polyline points="17 8 21 12 17 16" />
          <line x1="14" y1="5" x2="10" y2="19" />
        </svg>
      );
  }
}

export function AppBarCircleGlyph({
  kind,
}: {
  kind: "save" | "theme" | "lock" | "search";
}) {
  return (
    <svg width="40" height="40" viewBox="0 0 40 40" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
      <circle cx="20" cy="20" r="18" />
      {kind === "save" && (
        <>
          <rect x="13" y="13" width="14" height="14" />
          <line x1="16" y1="13" x2="16" y2="18" />
          <line x1="24" y1="13" x2="24" y2="18" />
          <line x1="16" y1="18" x2="24" y2="18" />
        </>
      )}
      {kind === "theme" && (
        <>
          <circle cx="20" cy="20" r="6" />
          <path d="M20 14a6 6 0 0 1 0 12z" fill="currentColor" />
        </>
      )}
      {kind === "lock" && (
        <>
          <rect x="14" y="19" width="12" height="9" />
          <path d="M16 19v-3a4 4 0 0 1 8 0v3" />
        </>
      )}
      {kind === "search" && (
        <>
          <circle cx="18.5" cy="18.5" r="5" />
          <line x1="22.3" y1="22.3" x2="26.5" y2="26.5" />
        </>
      )}
    </svg>
  );
}
