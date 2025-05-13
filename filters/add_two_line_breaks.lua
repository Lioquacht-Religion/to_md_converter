-- add two line breaks after each line
-- meant to be use for txt-files, which end their generally only on one newline-character
--

--TODO:
function Elem (el)
	el = pandoc.LineBreak
	return el
end
