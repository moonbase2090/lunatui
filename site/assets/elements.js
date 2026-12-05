(function () {
  var input = document.getElementById("finder");
  var label = document.querySelector('label[for="finder"]');
  var none = document.getElementById("none");
  if (!input) return;
  input.hidden = false;
  if (label) label.hidden = false;
  var entries = Array.prototype.slice.call(document.querySelectorAll(".entry"));
  input.addEventListener("input", function () {
    var query = input.value.trim().toLowerCase();
    var shown = 0;
    entries.forEach(function (entry) {
      var match = !query || entry.getAttribute("data-name").indexOf(query) !== -1;
      entry.hidden = !match;
      if (match) shown += 1;
    });
    none.hidden = shown !== 0;
  });
})();
