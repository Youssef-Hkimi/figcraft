// Moving between pages from code that isn't a component (after a file opens, go to the Canvas).
// The shell hands over the router's navigate function.

let navigator: (path: string) => void = () => {}

export function setNavigator(fn: (path: string) => void) {
  navigator = fn
}

export function go(path: string) {
  navigator(path)
}
