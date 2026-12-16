import { signal, View } from "nsh";
import {
  ActionCenterToggle,
  Alert,
  AlertAction,
  AlertDescription,
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertTitle,
  Body,
  Button,
  Command,
  CommandDialog,
  type CommandOption,
  ContactPicker,
  ContextMenu,
  ContextMenuCheckboxItem,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuRadioGroup,
  ContextMenuRadioItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuTrigger,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  ErrorBar,
  FileOpenPicker,
  FileSavePicker,
  FolderPicker,
  HoverCard,
  Menu,
  MenuItem,
  MenuLabel,
  MenuSeparator,
  OpenWithPicker,
  PerformanceProgressBar,
  PhoneNumberChooser,
  PhotoChooser,
  type PickerContactItem,
  type PickerFileEntry,
  type PickerPhotoItem,
  type PickerRingtoneItem,
  Popover,
  Progress,
  ProgressRing,
  RingtoneChooser,
  SelectionBar,
  SelectionBarAction,
  SharePicker,
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  Shimmer,
  Skeleton,
  Switch,
  Title,
  Tooltip,
  WpFeedback,
  dismissAllToasts,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const COMMANDS: CommandOption[] = [
  { id: "theme", label: "Switch Dark / Light mode", icon: "moon", shortcut: "Ctrl+T", group: "Appearance" },
  { id: "ac", label: "Open Action Center", icon: "bell", shortcut: "Ctrl+A", group: "System" },
  { id: "lock", label: "Lock Screen", icon: "lock", shortcut: "Ctrl+L", group: "System" },
  { id: "tasks", label: "Open Task Switcher", icon: "grid", shortcut: "Alt+Tab", group: "System" },
];

const SAMPLE_FILES: PickerFileEntry[] = [
  { path: "/Documents/wp8-notes.wdoc", name: "wp8-notes.wdoc", mime: "text/plain", sizeLabel: "18 KB", modified: "Today" },
  { path: "/Documents/budget.wxls", name: "budget.wxls", mime: "application/vnd.ms-excel", sizeLabel: "42 KB", modified: "Yesterday" },
  { path: "/Pictures/seattle.jpg", name: "seattle.jpg", mime: "image/jpeg", sizeLabel: "2.4 MB", modified: "Dec 14" },
];

const SAMPLE_PHOTOS: PickerPhotoItem[] = [
  { id: "p1", title: "Space Needle Sunset", album: "Camera Roll", date: "Dec 16", accent: "cyan" },
  { id: "p2", title: "Puget Sound Ferry", album: "Camera Roll", date: "Dec 14", accent: "cobalt" },
  { id: "p3", title: "Lumia Macro Study", album: "Saved Pictures", date: "Dec 10", accent: "magenta" },
];

const SAMPLE_CONTACTS: PickerContactItem[] = [
  { id: "c1", name: "Alex Mercer", phone: "+1 206-555-0142", email: "alex@contoso.com", company: "Contoso", accent: "cyan" },
  { id: "c2", name: "Mina Sato", phone: "+1 425-555-0199", email: "mina@fabrikam.com", company: "Fabrikam", accent: "emerald" },
  { id: "c3", name: "Liam Chen", phone: "+1 206-555-0175", email: "liam@northwind.com", company: "Northwind", accent: "amber" },
];

const SAMPLE_RINGTONES: PickerRingtoneItem[] = [
  { id: "lumia", name: "Lumia Chimes", category: "Windows Phone", durationLabel: "0:12" },
  { id: "nokia", name: "Nokia Tune", category: "Classic", durationLabel: "0:08" },
  { id: "pulse", name: "Metro Pulse", category: "Minimal", durationLabel: "0:10" },
];

export function OverlaysFeedbackPage(props: {
  onOpenActionCenter: () => void;
  onOpenTaskSwitcher: () => void;
  onLock: () => void;
  onToggleErrorBar: () => void;
  onOpenVolume: () => void;
  onOpenOobe: () => void;
  onOpenPowerOff: () => void;
  onOpenCortana: () => void;
  onOpenIncomingCall: () => void;
  onOpenPhoneCall: () => void;
}) {
  const progressVal = signal(64);
  const msgBoxOpen = signal(false);
  const dlgOpen = signal(false);
  const sheetOpen = signal(false);
  const drawerOpen = signal(false);
  const cmdOpen = signal(false);
  const selCount = signal(3);
  const autoSync = signal(true);
  const sortOrder = signal("name");
  const lastAction = signal("none");
  const dnd = signal(false);
  const activePicker = signal<string | null>(null);
  const pickerResult = signal("none");

  return (
    <Demos>
      <Section
        title="Progress, PerformanceProgressBar, ProgressRing, Skeleton & Shimmer"
        description="Determinate Metro bar, WP 5-dot PerformanceProgressBar, orbital ProgressRing, and flat 0px loading blocks."
      >
        <Row>
          <Button label="-15%" size="sm" onPress={() => progressVal.update((v) => Math.max(0, v - 15))} />
          <Button label="+15%" size="sm" onPress={() => progressVal.update((v) => Math.min(100, v + 15))} />
          <ProgressRing active />
        </Row>
        <View class="max-w-[420px] gap-3">
          <Progress value={progressVal()} />
          <PerformanceProgressBar active />
          <Row>
            <Skeleton class="h-8 w-36" />
            <Shimmer class="h-8 w-44" />
          </Row>
        </View>
      </Section>

      <Section
        title="Alert & ErrorBar"
        description="Inline 3px accent/danger stripe Alert and Win8 3rd-level top ErrorBar with explicit Close button."
      >
        <Alert variant="info">
          <AlertTitle title="Windows Phone Update Ready" />
          <AlertDescription description="8.10.15148 downloaded over Wi-Fi." />
          <AlertAction>
            <Button label="install" size="sm" variant="primary" onPress={() => toast("Installing update")} />
          </AlertAction>
        </Alert>
        <ErrorBar
          open
          tone="error"
          message="Cellular data connection lost while syncing Outlook Mail."
          actionLabel="retry"
          onAction={() => toast("Retrying sync")}
        />
        <Row>
          <Button label="toggle shell top ErrorBar" onPress={props.onToggleErrorBar} />
        </Row>
      </Section>

      <Section
        title="MessageBox (AlertDialog), Dialog, Sheet (SettingsFlyout) & Drawer"
        description="Top-docked full-width PhoneChromeBrush MessageBox/Dialog with Swivel entrance and right/bottom SettingsFlyout."
      >
        <Row>
          <Button label="open messagebox" variant="danger" onPress={() => msgBoxOpen.set(true)} />
          <Button label="open Dialog" onPress={() => dlgOpen.set(true)} />
          <Button label="SettingsFlyout (Sheet)" onPress={() => sheetOpen.set(true)} />
          <Button label="open Drawer" onPress={() => drawerOpen.set(true)} />
        </Row>

        <AlertDialog open={msgBoxOpen()} onOpenChange={({ open }) => msgBoxOpen.set(open)}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle text="Delete message thread?" />
              <AlertDialogDescription text="This will permanently remove all messages from this device." />
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel label="cancel" onPress={() => lastAction.set("MessageBox cancelled")} />
              <AlertDialogAction
                label="delete"
                variant="danger"
                onPress={() => {
                  lastAction.set("Thread deleted");
                  toast({ title: "Thread deleted", kind: "warning" });
                }}
              />
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>

        <Dialog open={dlgOpen()} onOpenChange={({ open }) => dlgOpen.set(open)}>
          <DialogContent>
            <DialogHeader>
              <DialogTitle text="Rename Start Group" />
              <DialogDescription text="Shown above the tile cluster on your Start Screen." />
            </DialogHeader>
            <DialogFooter>
              <DialogClose>
                <Button label="done" variant="primary" />
              </DialogClose>
            </DialogFooter>
          </DialogContent>
        </Dialog>

        <Sheet open={sheetOpen()} onOpenChange={({ open }) => sheetOpen.set(open)}>
          <SheetContent side="right" flyoutSize="narrow">
            <SheetHeader>
              <SheetTitle text="quick settings" />
              <SheetDescription text="WP8.1 / Win8 SettingsFlyout panel." />
            </SheetHeader>
            <View class="py-4">
              <Switch label="Quiet Hours" checked={dnd()} onChange={({ checked }) => dnd.set(checked)} />
            </View>
            <SheetFooter>
              <SheetClose>
                <Button label="close" variant="primary" />
              </SheetClose>
            </SheetFooter>
          </SheetContent>
        </Sheet>

        <Drawer open={drawerOpen()} onOpenChange={({ open }) => drawerOpen.set(open)}>
          <DrawerContent direction="bottom">
            <DrawerHeader>
              <DrawerTitle text="Share via" />
              <DrawerDescription text="Choose a Windows Phone share target." />
            </DrawerHeader>
            <DrawerFooter>
              <DrawerClose>
                <Button label="cancel" />
              </DrawerClose>
            </DrawerFooter>
          </DrawerContent>
        </Drawer>
      </Section>

      <Section
        title="ContextMenu, Menu, DropdownMenu, Command & Popover/HoverCard/Tooltip"
        description="WP ContextMenu (contrast card over dimmed 0.94 scaled background), DropdownMenu, Command palette, Popover, HoverCard, and Tooltip."
      >
        <Row>
          <ContextMenu
            trigger={<Button label="right-click / context menu" />}
            menu={
              <ContextMenuContent>
                <ContextMenuLabel label="Tile options" />
                <ContextMenuItem label="Pin to Start" icon="pin" onSelect={() => lastAction.set("Pinned")} />
                <ContextMenuCheckboxItem
                  label="Auto sync"
                  checked={autoSync()}
                  onCheckedChange={({ checked }) => autoSync.set(checked)}
                />
                <ContextMenuSeparator />
                <ContextMenuRadioGroup value={sortOrder()} onValueChange={({ value }) => sortOrder.set(value)}>
                  <ContextMenuRadioItem label="Sort by name" value="name" />
                  <ContextMenuRadioItem label="Sort by recent" value="recent" />
                </ContextMenuRadioGroup>
                <ContextMenuShortcut keys="Del" />
              </ContextMenuContent>
            }
          />

          <DropdownMenu>
            <DropdownMenuTrigger>
              <Button label="DropdownMenu" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
              <DropdownMenuLabel label="View" />
              <DropdownMenuItem label="Refresh" icon="refresh" onSelect={() => toast("Refreshed")} />
              <DropdownMenuCheckboxItem
                label="Auto sync"
                checked={autoSync()}
                onCheckedChange={({ checked }) => autoSync.set(checked)}
              />
              <DropdownMenuSeparator />
              <DropdownMenuItem label="Unpin" variant="destructive" onSelect={() => lastAction.set("Unpinned")} />
            </DropdownMenuContent>
          </DropdownMenu>

          <Menu trigger={<Button label="Menu" />}>
            <MenuLabel label="Quick actions" />
            <MenuItem label="Share" icon="share" onSelect={() => toast("Shared")} />
            <MenuSeparator />
            <MenuItem label="Delete" danger onSelect={() => toast("Deleted")} />
          </Menu>

          <Button label="CommandDialog" variant="primary" onPress={() => cmdOpen.set(true)} />
        </Row>

        <CommandDialog
          open={cmdOpen()}
          items={COMMANDS}
          onOpenChange={({ open }) => cmdOpen.set(open)}
          onSelect={({ id }) => {
            lastAction.set(`Command: ${id}`);
            cmdOpen.set(false);
            if (id === "ac") props.onOpenActionCenter();
            if (id === "lock") props.onLock();
            if (id === "tasks") props.onOpenTaskSwitcher();
          }}
        />

        <Command
          items={COMMANDS}
          onSelect={({ id }) => lastAction.set(`Inline command: ${id}`)}
        />

        <Row>
          <Popover trigger={<Button label="Popover" />}>
            <View class="gap-1">
              <Title text="Battery Saver" />
              <Body text="88% remaining · ~14h estimated." />
            </View>
          </Popover>

          <HoverCard trigger={<Button label="HoverCard" variant="ghost" />}>
            <View class="gap-1">
              <Title text="Lumia 1020" />
              <Body text="41 MP PureView · Windows Phone 8.1" />
            </View>
          </HoverCard>

          <Tooltip label="Pin tile to Start" shortcut="Ctrl+P">
            <Button label="Hover for Tooltip" variant="ghost" />
          </Tooltip>
        </Row>
        <Status text={`Last overlay action: ${lastAction()} · Sort=${sortOrder()}`} />
      </Section>

      <Section
        title="Toast, SelectionBar, ActionCenter, LockScreen & TaskSwitcher"
        description="Top full-width WP accent banner toasts, sticky multi-select SelectionBar, and whole-system overlays."
      >
        <Row>
          <Button label="info toast" variant="primary" onPress={() => toast({ title: "New email", description: "Subject: WP8.1 Launch", kind: "info" })} />
          <Button label="success toast" onPress={() => toast({ title: "Sync complete", kind: "success" })} />
          <Button label="warning toast" onPress={() => toast({ title: "Battery low (14%)", kind: "warning" })} />
          <Button label="clear toasts" variant="ghost" onPress={() => dismissAllToasts()} />
        </Row>

        <Row>
          <ActionCenterToggle label="wi-fi" icon="wifi" defaultActive detail="Contoso-5G" />
          <ActionCenterToggle label="bluetooth" icon="share" defaultActive={false} detail="Off" />
          <Button label="open ActionCenter" onPress={props.onOpenActionCenter} />
          <Button label="open TaskSwitcher" onPress={props.onOpenTaskSwitcher} />
          <Button label="open LockScreen" onPress={props.onLock} />
        </Row>

        <Row>
          <Button label={`SelectionBar (${selCount()})`} onPress={() => selCount.set(selCount() > 0 ? 0 : 3)} />
        </Row>
        <SelectionBar
          open={selCount() > 0}
          count={selCount()}
          label="selected items"
          onClear={() => selCount.set(0)}
        >
          <SelectionBarAction label="pin" icon="pin" onPress={() => toast("Pinned selected")} />
          <SelectionBarAction label="delete" icon="delete" destructive onPress={() => selCount.set(0)} />
        </SelectionBar>
      </Section>

      <Section
        title="Global System HUD & Overlays (R2)"
        description="Universal Volume Control, OOBE first-boot wizard, Slide-down PowerOffCurtain, Cortana search orb, IncomingCallBanner, and PhoneCallScreen."
      >
        <Row>
          <Button label="open VolumeOverlay" variant="primary" onPress={props.onOpenVolume} />
          <Button label="open CortanaOverlay" onPress={props.onOpenCortana} />
          <Button label="open OobeWizard" onPress={props.onOpenOobe} />
          <Button label="open PowerOffCurtain" onPress={props.onOpenPowerOff} />
          <Button label="open IncomingCallBanner" onPress={props.onOpenIncomingCall} />
          <Button label="open PhoneCallScreen" onPress={props.onOpenPhoneCall} />
          <Button label="WpFeedback sound" size="sm" onPress={() => WpFeedback.playSound("notify")} />
          <Button label="WpFeedback haptic" size="sm" onPress={() => WpFeedback.haptic("success")} />
        </Row>
      </Section>

      <Section
        title="System Contract Pickers (All 9 WP8.1 Pickers)"
        description="Full-screen Turnstile contract pickers: FileOpen, FileSave, Folder, Share, OpenWith, Photo, Contact, PhoneNumber, and Ringtone."
      >
        <Row>
          <Button label="FileOpenPicker" size="sm" onPress={() => activePicker.set("fileOpen")} />
          <Button label="FileSavePicker" size="sm" onPress={() => activePicker.set("fileSave")} />
          <Button label="FolderPicker" size="sm" onPress={() => activePicker.set("folder")} />
          <Button label="SharePicker" size="sm" onPress={() => activePicker.set("share")} />
          <Button label="OpenWithPicker" size="sm" onPress={() => activePicker.set("openWith")} />
          <Button label="PhotoChooser" size="sm" onPress={() => activePicker.set("photo")} />
          <Button label="ContactPicker" size="sm" onPress={() => activePicker.set("contact")} />
          <Button label="PhoneNumberChooser" size="sm" onPress={() => activePicker.set("phone")} />
          <Button label="RingtoneChooser" size="sm" onPress={() => activePicker.set("ringtone")} />
        </Row>
        <Status text={`Last picker result: ${pickerResult()}`} />

        <FileOpenPicker
          open={activePicker() === "fileOpen"}
          entries={SAMPLE_FILES}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onPick={({ files }) => {
            pickerResult.set(`FileOpen: ${files.map((f) => f.name).join(", ")}`);
            activePicker.set(null);
          }}
        />
        <FileSavePicker
          open={activePicker() === "fileSave"}
          defaultName="report.wdoc"
          entries={SAMPLE_FILES}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onSave={({ path }) => {
            pickerResult.set(`FileSave: ${path}`);
            activePicker.set(null);
          }}
        />
        <FolderPicker
          open={activePicker() === "folder"}
          allowCreate
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onPick={({ path }) => {
            pickerResult.set(`Folder: ${path}`);
            activePicker.set(null);
          }}
        />
        <SharePicker
          open={activePicker() === "share"}
          payload={{ title: "WP8.1 Gallery", text: "Check out nsh-wpui!", url: "https://wpui.dev" }}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onShareApp={({ appId }) => {
            pickerResult.set(`Share -> ${appId}`);
            activePicker.set(null);
          }}
          onCopyText={() => {
            pickerResult.set("Share -> copied text");
            activePicker.set(null);
          }}
        />
        <OpenWithPicker
          open={activePicker() === "openWith"}
          filePath="/Documents/wp8-notes.wdoc"
          mime="text/plain"
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onSelectApp={({ appId }) => {
            pickerResult.set(`OpenWith -> ${appId}`);
            activePicker.set(null);
          }}
        />
        <PhotoChooser
          open={activePicker() === "photo"}
          photos={SAMPLE_PHOTOS}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onPick={({ photos }) => {
            pickerResult.set(`Photo: ${photos.map((p) => p.title).join(", ")}`);
            activePicker.set(null);
          }}
        />
        <ContactPicker
          open={activePicker() === "contact"}
          contacts={SAMPLE_CONTACTS}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onPick={({ contacts }) => {
            pickerResult.set(`Contact: ${contacts.map((c) => c.name).join(", ")}`);
            activePicker.set(null);
          }}
        />
        <PhoneNumberChooser
          open={activePicker() === "phone"}
          contacts={SAMPLE_CONTACTS}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onPick={({ choice }) => {
            pickerResult.set(`Phone: ${choice.name} (${choice.phone})`);
            activePicker.set(null);
          }}
        />
        <RingtoneChooser
          open={activePicker() === "ringtone"}
          selected="lumia"
          ringtones={SAMPLE_RINGTONES}
          onOpenChange={({ open }) => { if (!open) activePicker.set(null); }}
          onPick={({ id }) => {
            pickerResult.set(`Ringtone: ${id}`);
            activePicker.set(null);
          }}
        />
      </Section>
    </Demos>
  );
}
