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
  HoverCard,
  Menu,
  MenuItem,
  MenuLabel,
  MenuSeparator,
  PerformanceProgressBar,
  Popover,
  Progress,
  ProgressRing,
  SelectionBar,
  SelectionBarAction,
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

export function OverlaysFeedbackPage(props: {
  onOpenActionCenter: () => void;
  onOpenTaskSwitcher: () => void;
  onLock: () => void;
  onToggleErrorBar: () => void;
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
    </Demos>
  );
}
