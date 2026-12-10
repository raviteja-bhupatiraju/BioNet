-- Links between the documents: foo.md -> foo.html (README.md -> index.html); links to repository-only pages
-- (any other folder) lose the link and keep their text.
function Link(l)
  local t = l.target
  if t:match("^https?:") or t:match("^mailto:") or t:sub(1,1) == "#" then return nil end
  local path, frag = t:match("^([^#]*)(#?.*)$")
  if path:match("%.md$") then
    if path:match("/") then return l.content end
    path = path:gsub("^README%.md$", "index.md")
    l.target = path:gsub("%.md$", ".html") .. frag
    return l
  end
end
