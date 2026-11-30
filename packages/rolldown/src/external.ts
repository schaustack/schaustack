import { builtinModules } from "node:module"
import type { ExternalOption } from "rolldown"
import type { PackageJson } from "./types.ts"

const dependencyFields = ["dependencies", "peerDependencies", "optionalDependencies"] as const

function escape(value: string): string {
  return value.replaceAll(/[.*+?^${}()|[\]\\]/gu, "\\$&")
}

function packagePattern(name: string): RegExp {
  return new RegExp(`^${escape(name)}(?:/.*)?$`, "u")
}

function builtinPatterns(): RegExp[] {
  return builtinModules.flatMap((name) => {
    const patterns = [packagePattern(name)]
    if (!name.startsWith("node:")) patterns.push(packagePattern(`node:${name}`))
    return patterns
  })
}

export function externalize(
  pkg: PackageJson,
  extra: readonly (string | RegExp)[] = [],
): ExternalOption {
  const dependencies = new Set<string>()
  for (const field of dependencyFields) {
    for (const name of Object.keys(pkg[field] ?? {})) dependencies.add(name)
  }
  return [...[...dependencies].map((name) => packagePattern(name)), ...builtinPatterns(), ...extra]
}
