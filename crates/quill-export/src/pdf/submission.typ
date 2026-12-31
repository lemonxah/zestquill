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

#set document(title: book.title, author: book.author)
#set page(
  width: look.page.at(0) * 1pt,
  height: look.page.at(1) * 1pt,
  margin: 72pt,
  header-ascent: 18pt,
  header: none,
)
#set text(
  font: look.fonts,
  size: size,
  lang: look.lang,
  region: look.region,
  hyphenate: false,
  top-edge: 0.75em,
  bottom-edge: -0.25em,
)
#set par(justify: false, leading: lead, spacing: lead)

#let centred(body) = align(center, body)
#let verse(all) = block(
  above: lead + line,
  below: lead + line,
  inset: (left: 72pt),
  par(first-line-indent: 0pt, runs(all)),
)

#{
  set par(leading: 0.2em, spacing: 0.2em)
  for one in look.contact { par[#one] }
}
#place(top + center, dy: 0.36 * look.page.at(1) * 1pt - 72pt, block(width: 100%, {
  par[#book.title]
  if book.subtitle != "" { par[#book.subtitle] }
  if look.byline != "" { par[#look.byline] }
  v(line)
  par[#look.count]
}))
#counter(page).update(0)
#pagebreak()
#set page(header: context align(right)[#look.running#counter(page).display("1")])

#for (at, one) in book.chapters.enumerate() {
  if at != 0 { pagebreak(weak: true) }
  show heading: it => {
    set text(size: size, weight: "regular")
    v(6 * line)
    centred({
      if one.label != "" { par[#one.label] }
      if one.title != "" { par[#one.title] }
    })
    v(line + lead)
  }
  heading(level: 1, bookmarked: true, one.name)
  set par(first-line-indent: (amount: 36pt, all: true))
  for block in one.blocks {
    if block == none { centred(par(first-line-indent: 0pt)[\#]) }
    else if type(block) == dictionary { verse(block.verse) }
    else { par(runs(block)) }
  }
}
