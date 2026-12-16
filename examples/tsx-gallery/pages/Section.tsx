import type { JSX } from "nsh";
import { View } from "nsh";
import { Body, Caption, Title } from "nsh-wpui";

export function Demos(props: { children: JSX.Element }) {
  return <View class="w-full gap-6 pb-8">{props.children}</View>;
}

export function Section(props: { title: string; description?: string; children: JSX.Element }) {
  return (
    <View class="w-full gap-2">
      <View class="gap-0.5">
        <Title text={props.title} />
        <If when={props.description}>
          <Caption text={props.description!} />
        </If>
      </View>
      <View class="w-full gap-3 border-2 border-border bg-surface p-4">{props.children}</View>
    </View>
  );
}

export function Row(props: { children: JSX.Element }) {
  return <View class="flex-row flex-wrap items-center gap-3">{props.children}</View>;
}

export function Status(props: { text: string }) {
  return <Body text={props.text} class="text-subtle" />;
}
