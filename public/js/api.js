// API Client for StreamMax

const API_BASE = '';  // Same origin

class API {
    /**
     * Fetch events from the API
     * @param {Object} filters - Filter parameters
     * @returns {Promise<Object>} Events data
     */
    static async fetchEvents(filters = {}) {
        try {
            const params = new URLSearchParams();

            if (filters.search) {
                params.append('search', filters.search);
            }
            if (filters.category) {
                params.append('category', filters.category);
            }
            if (filters.league) {
                params.append('league', filters.league);
            }
            if (filters.live_only !== undefined) {
                params.append('live_only', filters.live_only);
            }
            if (filters.include_finished !== undefined) {
                params.append('include_finished', filters.include_finished);
            }
            if (filters.limit) {
                params.append('limit', filters.limit);
            }
            if (filters.offset) {
                params.append('offset', filters.offset);
            }

            const url = `${API_BASE}/api/events${params.toString() ? '?' + params.toString() : ''}`;
            const response = await fetch(url);

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            return await response.json();
        } catch (error) {
            console.error('Failed to fetch events:', error);
            throw error;
        }
    }

    /**
     * Fetch a single event by ID
     * @param {string} id - Event ID
     * @returns {Promise<Object>} Event data
     */
    static async fetchEvent(id) {
        try {
            const response = await fetch(`${API_BASE}/api/events/${id}`);

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            return await response.json();
        } catch (error) {
            console.error('Failed to fetch event:', error);
            throw error;
        }
    }

    /**
     * Fetch health status
     * @returns {Promise<Object>} Health data
     */
    static async fetchHealth() {
        try {
            const response = await fetch(`${API_BASE}/api/health`);

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            return await response.json();
        } catch (error) {
            console.error('Failed to fetch health:', error);
            throw error;
        }
    }
}

// Export for use in other modules
window.API = API;
