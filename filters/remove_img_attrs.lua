-- Pandoc Lua Filter for removing attribute on images

function Image (img)
  img.attr = pandoc.Attr{}
  return img
end

