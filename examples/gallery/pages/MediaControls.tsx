import { signal, View } from "nsh";
import {
  Badge,
  Body,
  Button,
  Caption,
  type CameraCaptureResult,
  type CameraGridMode,
  type CameraLensFilter,
  type CameraLensItem,
  CameraViewfinder,
  type InkColorRole,
  InkPresenter,
  type InkStroke,
  Lens,
  Map,
  type MapLayer,
  type MapPushpin,
  type MapRoute,
  type MediaKind,
  MediaPlayer,
  type MediaRepeatMode,
  WpKernel,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const LENSES: CameraLensItem[] = [
  { id: "pro", name: "Lumia Camera", description: "Manual Pro arc dials", icon: "camera", filter: "none" },
  { id: "mono", name: "Noir Mono", description: "High-contrast B&W", icon: "eye", filter: "mono" },
  { id: "vivid", name: "Lumia Vivid", description: "Saturated daylight", icon: "sun", filter: "vivid" },
  { id: "vision", name: "Bing Vision", description: "Scan text & QR", icon: "search", filter: "bingVision" },
];

const PUSHPINS: MapPushpin[] = [
  { id: "needle", label: "Space Needle", lat: 47.6205, lon: -122.3493, accent: "cyan", icon: "star", selected: true },
  { id: "pike", label: "Pike Place", lat: 47.6097, lon: -122.3425, accent: "emerald", icon: "pin" },
  { id: "campus", label: "Redmond", lat: 47.6423, lon: -122.1369, accent: "amber", icon: "home" },
];

const ROUTES: MapRoute[] = [
  {
    label: "Downtown Loop",
    points: [
      { lat: 47.6097, lon: -122.3425 },
      { lat: 47.6152, lon: -122.3461 },
      { lat: 47.6205, lon: -122.3493 },
    ],
  },
];

export function MediaControlsPage() {
  // MediaPlayer state
  const mediaKind = signal<MediaKind>("audio");
  const mediaCompact = signal(false);
  const mediaPlaying = signal(false);
  const mediaRepeat = signal<MediaRepeatMode>("off");
  const mediaShuffle = signal(false);
  const mediaTrackIdx = signal(0);
  const tracks = [
    { title: "Lumia Horizon", artist: "Zune Pass", album: "Metro Sessions" },
    { title: "Cyan Pulse", artist: "Surface Ensemble", album: "OLED Acoustics" },
  ];

  // InkPresenter state
  const inkColor = signal<InkColorRole>("accent");
  const inkWidth = signal(3);
  const inkEraser = signal(false);
  const inkStrokes = signal<InkStroke[]>([]);

  // Map state
  const mapLayer = signal<MapLayer>("road");
  const mapZoom = signal(12);
  const selectedPin = signal("needle");

  // CameraViewfinder & Lens state
  const proMode = signal(true);
  const gridMode = signal<CameraGridMode>("thirds");
  const selectedLensId = signal("pro");
  const lensFilter = signal<CameraLensFilter>("none");
  const lastCapture = signal<CameraCaptureResult | null>(null);

  // WpKernel state
  const kernelVersion = signal(0);
  WpKernel.onChange((v) => kernelVersion.set(v));
  const vfsNoteStatus = signal("idle");

  const currentTrack = () => tracks[mediaTrackIdx() % tracks.length];

  return (
    <Demos>
      <Section
        title="MediaPlayer (Zune Audio & Video)"
        description="Official Zune transport controls with animated EQ visualizer, repeat/shuffle, and compact mini-bar mode."
      >
        <Row>
          <Button
            label={mediaKind() === "audio" ? "mode: audio" : "mode: video"}
            onPress={() => mediaKind.set(mediaKind() === "audio" ? "video" : "audio")}
          />
          <Button
            label={mediaCompact() ? "full player" : "compact mini bar"}
            onPress={() => mediaCompact.update((v) => !v)}
          />
        </Row>
        <MediaPlayer
          kind={mediaKind()}
          title={currentTrack().title}
          artist={currentTrack().artist}
          album={currentTrack().album}
          playing={mediaPlaying()}
          repeat={mediaRepeat()}
          shuffle={mediaShuffle()}
          compact={mediaCompact()}
          duration={214}
          onPlayChange={({ playing }) => mediaPlaying.set(playing)}
          onNext={() => mediaTrackIdx.update((i) => (i + 1) % tracks.length)}
          onPrev={() => mediaTrackIdx.update((i) => (i + tracks.length - 1) % tracks.length)}
          onRepeatChange={({ repeat }) => mediaRepeat.set(repeat)}
          onShuffleChange={({ shuffle }) => mediaShuffle.set(shuffle)}
        />
        <Status
          text={`Track: ${currentTrack().title} · Playing=${mediaPlaying()} · Repeat=${mediaRepeat()} · Shuffle=${mediaShuffle()}`}
        />
      </Section>

      <Section
        title="InkPresenter (Handwriting & Sketch)"
        description="Metro ink canvas with theme-bound ink roles, stroke width selector, eraser, and undo."
      >
        <Row>
          {(["accent", "foreground", "danger", "success"] as InkColorRole[]).map((role) => (
            <Button
              label={role}
              size="sm"
              variant={inkColor() === role && !inkEraser() ? "primary" : "default"}
              onPress={() => {
                inkEraser.set(false);
                inkColor.set(role);
              }}
            />
          ))}
          <Button
            label={inkEraser() ? "eraser: on" : "eraser: off"}
            size="sm"
            variant={inkEraser() ? "danger" : "default"}
            onPress={() => inkEraser.update((v) => !v)}
          />
          <Button
            label={`width ${inkWidth()}pt`}
            size="sm"
            onPress={() => inkWidth.set(inkWidth() === 3 ? 6 : inkWidth() === 6 ? 2 : 3)}
          />
        </Row>
        <InkPresenter
          strokes={inkStrokes()}
          color={inkColor()}
          strokeWidth={inkWidth()}
          eraser={inkEraser()}
          height={220}
          showToolbar
          onStrokesChange={({ strokes }) => inkStrokes.set(strokes)}
          onClear={() => {
            inkStrokes.set([]);
            toast("Ink canvas cleared");
          }}
        />
        <Status text={`Ink strokes: ${inkStrokes().length} · Color=${inkColor()} · Eraser=${inkEraser()}`} />
      </Section>

      <Section
        title="Map (Metro Layers, Pushpins & Routes)"
        description="Vector Metro road/aerial/dark/transit map with interactive pushpins, routes, and zoom controls."
      >
        <Row>
          {(["road", "aerial", "dark", "transit"] as MapLayer[]).map((l) => (
            <Button
              label={l}
              size="sm"
              variant={mapLayer() === l ? "primary" : "default"}
              onPress={() => mapLayer.set(l)}
            />
          ))}
        </Row>
        <Map
          layer={mapLayer()}
          zoom={mapZoom()}
          pushpins={PUSHPINS.map((p) => ({ ...p, selected: p.id === selectedPin() }))}
          routes={ROUTES}
          height={280}
          onLayerChange={({ layer }) => mapLayer.set(layer)}
          onZoomChange={({ zoom }) => mapZoom.set(Math.round(zoom * 10) / 10)}
          onPushpinPress={({ id }) => {
            selectedPin.set(id);
            toast(`Selected pushpin: ${id}`);
          }}
        />
        <Status text={`Map layer=${mapLayer()} · zoom=${mapZoom()} · selected=${selectedPin()}`} />
      </Section>

      <Section
        title="CameraViewfinder & Lens (Lumia Pro Arc Dials)"
        description="Viewfinder with tap-to-focus reticle, Lumia Pro concentric arc parameter dials, and standalone Lens switcher."
      >
        <Row>
          <Button
            label={proMode() ? "pro dials: on" : "pro dials: off"}
            variant={proMode() ? "primary" : "default"}
            onPress={() => proMode.update((v) => !v)}
          />
          {(["none", "thirds", "golden", "crosshair"] as CameraGridMode[]).map((g) => (
            <Button
              label={`grid:${g}`}
              size="sm"
              variant={gridMode() === g ? "primary" : "default"}
              onPress={() => gridMode.set(g)}
            />
          ))}
        </Row>
        <Lens
          items={LENSES}
          selected={selectedLensId()}
          onSelect={({ item }) => {
            selectedLensId.set(item.id);
            lensFilter.set(item.filter ?? "none");
          }}
        />
        <CameraViewfinder
          proMode={proMode()}
          grid={gridMode()}
          lens={lensFilter()}
          lenses={LENSES}
          height={340}
          onLensChange={({ filter }) => lensFilter.set(filter)}
          onCapture={({ result }) => {
            lastCapture.set(result);
            toast(`Captured ${result.mode ?? "photo"} (ISO ${result.iso}, ${result.shutterLabel})`);
          }}
        />
        <Status
          text={
            lastCapture()
              ? `Last capture: filter=${lastCapture()!.filter ?? "none"} · ISO ${lastCapture()!.iso} · ${lastCapture()!.shutterLabel}`
              : `Active lens filter: ${lensFilter()} · Pro=${proMode()}`
          }
        />
      </Section>

      <Section
        title="WpKernel OS Runtime & VFS Inspector"
        description="Live bridge to AppKernel manifests, lifecycle backstack, SettingsStore, ActionCenterBus, and VFS."
      >
        <Row>
          <Badge label={`Apps: ${(void kernelVersion(), WpKernel.apps().length)}`} variant="accent" />
          <Badge label={`Installed: ${(void kernelVersion(), WpKernel.installedApps().length)}`} />
          <Badge label={`VFS Total: ${(void kernelVersion(), WpKernel.vfsUsage().total)} B`} />
          <Badge label={`24h: ${(void kernelVersion(), WpKernel.getSetting("h24") ?? "false")}`} />
        </Row>
        <Row>
          <Button
            label="launch calculator in kernel"
            variant="primary"
            onPress={() => {
              WpKernel.launch("calculator");
              toast("WpKernel launched calculator");
            }}
          />
          <Button
            label="kernel goBack"
            onPress={() => {
              const popped = WpKernel.goBack();
              toast(popped ? "Popped kernel backstack" : "Backstack empty");
            }}
          />
          <Button
            label="write vfs note"
            onPress={() => {
              WpKernel.vfsWrite("/Documents/gallery-note.txt", "text/plain", "Created from TSX Gallery");
              const docs = WpKernel.vfsList("/Documents");
              if (docs.some((e) => e.name === "gallery-note.txt")) {
                vfsNoteStatus.set("wrote /Documents/gallery-note.txt");
              }
            }}
          />
          <Button
            label="toggle 24h setting"
            onPress={() => {
              const cur = WpKernel.getSetting("h24") === "true";
              WpKernel.setSetting("h24", cur ? "false" : "true");
            }}
          />
          <Button
            label="kernel notify"
            onPress={() => {
              WpKernel.notify({
                id: `kern-${Date.now()}`,
                app: "WPKERNEL",
                title: "Background Tile & Toast",
                body: "Dispatched via WpKernel.notify()",
                time: "now",
                icon: "bell",
              });
            }}
          />
        </Row>
        <Body
          text={`Running (${(void kernelVersion(), WpKernel.running().length)}): ${WpKernel.running().map((r) => r.id).join(", ") || "none"} · Backstack: ${WpKernel.backstack().join(" -> ") || "empty"}`}
        />
        <Status text={`VFS: ${vfsNoteStatus()}`} />
        <Caption text={`Kernel version: ${kernelVersion()}`} />
      </Section>
    </Demos>
  );
}
