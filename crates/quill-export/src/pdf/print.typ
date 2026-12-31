#let book = json("book.json")
#let look = json("look.json")
#let size = look.size * 1pt
#let line = look.line * 1pt
#let lead = line - size

#let piece(one) = {
  if one == none { linebreak() }
  else if type(one) == str { [#one] }
  else {
    let (text-of, kind) = one
    let body = [#text-of]
    if kind.bit-and(4) != 0 { body = smallcaps(body) }
    if kind.bit-and(2) != 0 { body = text(weight: "bold", body) }
    if kind.bit-and(1) != 0 { body = emph(body) }
    body
  }
}
#let runs(all) = for one in all { piece(one) }
#let caps(body, tracking: 0.08em) = text(tracking: tracking, smallcaps(all: true, body))

#let place-of() = {
  let own = here().page()
  let opened = query(<open>)
  let (low, high) = (0, opened.len())
  while low < high {
    let middle = calc.quo(low + high, 2)
    if opened.at(middle).location().page() <= own { low = middle + 1 } else { high = middle }
  }
  if low == 0 { return none }
  let ends = query(<shut>).at(low - 1, default: none)
  if ends != none and ends.location().page() < own { return none }
  (
    is-first: opened.at(low - 1).location().page() == own,
    is-bare: book.chapters.at(opened.at(low - 1).value).blocks.len() == 0,
    is-left: calc.even(counter(page).get().first()),
  )
}

#let head() = context {
  let place = place-of()
  if place == none or place.is-first { return }
  let number = counter(page).display("1")
  let words = if place.is-left and look.left-head != "" { look.left-head } else { look.right-head }
  let words = caps(text(size: 0.82em, words))
  let is-fitting = measure(words).width < look.width * 1pt - 5 * size
  let words = if is-fitting { words }
  if place.is-left {
    grid(columns: (2.5em, 1fr, 2.5em), number, align(center, words), none)
  } else {
    grid(columns: (2.5em, 1fr, 2.5em), none, align(center, words), align(right, number))
  }
}

#let foot() = context {
  let place = place-of()
  if place != none and place.is-first and not place.is-bare { align(center, counter(page).display("1")) }
}

#set document(title: book.title, author: book.author)
#set page(
  width: look.page.at(0) * 1pt,
  height: look.page.at(1) * 1pt,
  margin: if look.is-mirrored {
    (inside: look.inside * 1pt, outside: look.outside * 1pt, top: look.top * 1pt, bottom: look.bottom * 1pt)
  } else {
    (x: look.outside * 1pt, top: look.top * 1pt, bottom: look.bottom * 1pt)
  },
  header-ascent: line,
  footer-descent: line,
  header: head(),
  footer: foot(),
)
#set text(
  font: look.fonts,
  size: size,
  lang: look.lang,
  region: look.region,
  hyphenate: true,
  number-type: "old-style",
  top-edge: 0.75em,
  bottom-edge: -0.25em,
)
#set par(
  justify: true,
  leading: lead,
  spacing: lead,
  first-line-indent: look.indent * 1pt,
  justification-limits: (spacing: (min: 78%, max: 150%), tracking: (min: -0.01em, max: 0.015em)),
)
#set smallcaps(all: false)
#show link: it => it

#let centred(body) = {
  set par(justify: false, first-line-indent: 0pt)
  set text(hyphenate: false)
  align(center, body)
}

#let on-grid(lines, body, below: 0) = context {
  let need = measure(body, width: look.width * 1pt).height
  let lines = calc.max(lines, calc.ceil((need + lead) / line - 0.01))
  block(
    height: lines * line - lead,
    width: 100%,
    below: lead + below * line,
    sticky: true,
    align(bottom, body),
  )
}

#let opening(label, title) = on-grid(look.sink, below: 2, centred({
  set text(size: size, weight: "regular")
  if label != "" { caps(label, tracking: 0.14em) }
  if label != "" and title != "" { v(0.7 * line, weak: true) }
  if title != "" {
    set par(leading: 0.2em)
    text(size: 1.7em, title)
  }
}))

#let rest = block(
  above: lead + line,
  below: lead + line,
  width: 100%,
  height: size,
  align(center, text(baseline: look.mark-drop * 1em, look.mark)),
)

#let trimmed(all) = {
  if all.len() == 0 { return all }
  let last = all.last()
  let cut(text) = text.trim(" ", at: end)
  let last = if type(last) == str { cut(last) } else { (cut(last.at(0)), last.at(1)) }
  all.slice(0, -1) + (last,)
}

#let dropped(one, first) = context {
  let shape(high) = text(size: high, top-edge: "cap-height", bottom-edge: "baseline", runs(one.drop.cap))
  let ratio = measure(shape(100pt)).height / 100pt
  if ratio < 0.3 { return par(runs(first)) }
  let cap = shape((2 * line + ratio * size) / ratio)
  let wide = measure(cap).width + 0.14 * size
  let words = one.drop.words
  let lines-in(count) = {
    let body = par(words.slice(0, count).map(runs).join())
    let high = measure(body, width: look.width * 1pt - wide).height
    calc.round((high + lead) / line)
  }
  if lines-in(words.len()) < 3 { return par(runs(first)) }
  let (low, high) = (1, words.len())
  while low < high {
    let middle = calc.quo(low + high + 1, 2)
    if lines-in(middle) <= 3 { low = middle } else { high = middle - 1 }
  }
  let after = words.slice(low).join(default: ()) + one.drop.rest
  let beside = words.slice(0, low)
  let beside = if after.len() == 0 { beside.map(runs).join() } else {
    beside.push(trimmed(beside.pop()))
    beside.map(runs).join() + linebreak(justify: true)
  }
  block(above: 0pt, below: lead, height: 3 * line - lead, width: 100%, breakable: false, grid(
    columns: (wide, 1fr),
    pad(top: (0.75 - ratio) * size, cap),
    par(beside),
  ))
  if after.len() != 0 { par(first-line-indent: 0pt, runs(after)) }
}

#let stanza(lines) = block(
  above: lead + line,
  below: lead + line,
  breakable: lines.len() > 8,
  inset: (left: 2 * look.indent * 1pt),
  lines.map(one => par(runs(one))).join(),
)

#let verse(all) = {
  set par(justify: false, first-line-indent: 0pt, hanging-indent: look.indent * 1pt)
  set text(hyphenate: false)
  all.split(none).split(()).filter(lines => lines.len() != 0).map(stanza).join()
}

#let told(one) = {
  for (at, piece) in one.blocks.enumerate() {
    if piece == none { rest }
    else if type(piece) == dictionary { verse(piece.verse) }
    else if at == 0 and one.drop != none { dropped(one, piece) }
    else { par(runs(piece)) }
  }
}

#let sheet(at, one) = {
  [#metadata(at)<open>]
  {
    show heading: it => opening(one.label, one.title)
    heading(level: 1, outlined: true, bookmarked: true, one.name)
  }
  told(one)
  [#metadata(at)<shut>]
}

#let quiet(body) = {
  set par(first-line-indent: 0pt)
  body
}
#let lines-of(all) = all.map(one => {
  if one == none { rest } else if type(one) == dictionary { par(runs(one.verse)) } else { par(runs(one)) }
}).join()
#let next = if look.is-mirrored { pagebreak(to: "odd", weak: true) } else { pagebreak(weak: true) }

#if look.cover != none {
  page(margin: 0pt, header: none, footer: none, image(look.cover, width: 100%, height: 100%, fit: "contain"))
}

#if look.is-mirrored {
  v(look.sink * line)
  centred(text(size: 1.15em, caps(book.title)))
  pagebreak(to: "odd")
}

#{
  v(look.sink * 0.8 * line)
  centred({
    set par(leading: 0.2em)
    text(size: 2.2em, book.title)
    if book.subtitle != "" {
      v(0.9 * line, weak: true)
      par(text(size: 1.2em, style: "italic", book.subtitle))
    }
    v(2.5 * line)
    text(size: 1.2em, caps(book.author))
    v(1fr)
    if book.series != "" { par(text(style: "italic", book.series)) }
    if book.publisher != "" { par(caps(text(size: 0.9em, book.publisher))) }
  })
}
#pagebreak()

#if book.copyright.len() != 0 {
  v(1fr)
  set text(size: 0.82em)
  set par(justify: false, first-line-indent: 0pt, leading: 0.35em, spacing: 1em)
  lines-of(book.copyright)
}

#if book.dedication.len() != 0 {
  next
  v(look.sink * line)
  centred(emph(lines-of(book.dedication)))
}

#if book.epigraph.len() != 0 {
  next
  v(look.sink * line)
  pad(x: 8%, quiet({
    set par(justify: false, spacing: lead + 0.5 * line)
    lines-of(book.epigraph)
  }))
}

#if look.contents != none {
  next
  on-grid(4, below: 2, centred(text(size: 1.4em, look.contents)))
  quiet(context {
    set par(justify: false)
    let is-long = book.chapters.len() * 1.35 + 6 > look.lines
    let apart = if is-long { 0pt } else { 0.35 * line }
    for one in query(<open>) {
      let at = one.location()
      let own = book.chapters.at(one.value)
      let number = counter(page).at(at).first()
      let has-both = own.label != "" and own.title != ""
      block(above: lead + apart, link(at, grid(
        columns: (1fr, auto),
        column-gutter: 1em,
        {
          if own.label != "" { caps(text(size: 0.85em, own.label)) }
          if has-both { h(0.8em) }
          own.title
        },
        align(bottom, [#number]),
      )))
    }
  })
}

#for (at, one) in book.chapters.enumerate() {
  if at == 0 {
    if look.is-mirrored { pagebreak(to: "odd", weak: true) } else { pagebreak(weak: true) }
    counter(page).update(1)
  } else if look.is-right { next } else { pagebreak(weak: true) }
  sheet(at, one)
}

#if book.about.len() != 0 {
  if look.is-right { next } else { pagebreak(weak: true) }
  on-grid(look.sink, below: 2, centred(text(size: 1.4em, look.about)))
  told((blocks: book.about, drop: none))
}
