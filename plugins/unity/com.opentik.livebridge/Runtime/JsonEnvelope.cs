using System.Text;

namespace OpenTik.LiveBridge
{
    /// <summary>
    /// Separa o envelope do WebSocket ({ "type": "...", "data": ... }) sem
    /// depender de Newtonsoft/System.Text.Json. O payload bruto de `data` é
    /// então convertido com JsonUtility no tipo adequado.
    /// </summary>
    public static class JsonEnvelope
    {
        public static bool TrySplit(string json, out string type, out string dataJson)
        {
            type = null;
            dataJson = null;
            if (string.IsNullOrEmpty(json)) return false;

            int i = 0;
            SkipWs(json, ref i);
            if (i >= json.Length || json[i] != '{') return false;
            i++;

            while (i < json.Length)
            {
                SkipWs(json, ref i);
                if (i >= json.Length) return false;
                if (json[i] == '}') break;
                if (json[i] != '"') return false;

                string key = ReadString(json, ref i);
                SkipWs(json, ref i);
                if (i >= json.Length || json[i] != ':') return false;
                i++;
                SkipWs(json, ref i);

                int start = i;
                int end = SkipValue(json, i);
                if (end < 0) return false;
                string raw = json.Substring(start, end - start);
                i = end;

                if (key == "type")
                {
                    if (raw.Length >= 2 && raw[0] == '"' && raw[raw.Length - 1] == '"')
                        type = Unescape(raw.Substring(1, raw.Length - 2));
                }
                else if (key == "data")
                {
                    dataJson = raw;
                }

                SkipWs(json, ref i);
                if (i < json.Length && json[i] == ',') { i++; continue; }
                if (i < json.Length && json[i] == '}') break;
                return false;
            }
            return type != null && dataJson != null;
        }

        private static void SkipWs(string s, ref int i)
        {
            while (i < s.Length && (s[i] == ' ' || s[i] == '\n' || s[i] == '\r' || s[i] == '\t')) i++;
        }

        private static string ReadString(string s, ref int i)
        {
            // i aponta para a aspa inicial.
            i++;
            int start = i;
            while (i < s.Length)
            {
                if (s[i] == '\\') { i += 2; continue; }
                if (s[i] == '"')
                {
                    string raw = s.Substring(start, i - start);
                    i++;
                    return Unescape(raw);
                }
                i++;
            }
            return "";
        }

        private static int SkipValue(string s, int i)
        {
            if (i >= s.Length) return -1;
            char c = s[i];
            if (c == '"')
            {
                i++;
                while (i < s.Length)
                {
                    if (s[i] == '\\') { i += 2; continue; }
                    if (s[i] == '"') return i + 1;
                    i++;
                }
                return -1;
            }
            if (c == '{' || c == '[')
            {
                int depth = 0;
                bool inString = false;
                for (; i < s.Length; i++)
                {
                    char ch = s[i];
                    if (inString)
                    {
                        if (ch == '\\') { i++; continue; }
                        if (ch == '"') inString = false;
                        continue;
                    }
                    if (ch == '"') { inString = true; continue; }
                    if (ch == '{' || ch == '[') depth++;
                    else if (ch == '}' || ch == ']')
                    {
                        depth--;
                        if (depth == 0) return i + 1;
                    }
                }
                return -1;
            }
            // Número, booleano ou null.
            int start = i;
            while (i < s.Length && s[i] != ',' && s[i] != '}' && s[i] != ']' && s[i] != ' ' && s[i] != '\n' && s[i] != '\r' && s[i] != '\t') i++;
            return i > start ? i : -1;
        }

        private static string Unescape(string s)
        {
            if (s.IndexOf('\\') < 0) return s;
            var sb = new StringBuilder(s.Length);
            for (int i = 0; i < s.Length; i++)
            {
                char c = s[i];
                if (c != '\\' || i + 1 >= s.Length) { sb.Append(c); continue; }
                char n = s[++i];
                switch (n)
                {
                    case '"': sb.Append('"'); break;
                    case '\\': sb.Append('\\'); break;
                    case '/': sb.Append('/'); break;
                    case 'n': sb.Append('\n'); break;
                    case 'r': sb.Append('\r'); break;
                    case 't': sb.Append('\t'); break;
                    case 'b': sb.Append('\b'); break;
                    case 'f': sb.Append('\f'); break;
                    case 'u':
                        if (i + 4 < s.Length)
                        {
                            string hex = s.Substring(i + 1, 4);
                            int code;
                            if (int.TryParse(hex, System.Globalization.NumberStyles.HexNumber, System.Globalization.CultureInfo.InvariantCulture, out code))
                            {
                                sb.Append((char)code);
                                i += 4;
                            }
                        }
                        break;
                    default: sb.Append(n); break;
                }
            }
            return sb.ToString();
        }
    }
}
