export type GlobModules<Module> = Record<string, Module>

declare global {
  interface ImportMeta {
    glob<Module = unknown>(
      pattern: string | readonly string[],
      options?: { eager?: boolean; import?: string },
    ): GlobModules<Module>
  }
}
